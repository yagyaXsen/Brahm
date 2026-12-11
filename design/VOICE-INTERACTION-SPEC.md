# Voice interaction specification

How Brahm speaks, listens and confirms. The design is final; the engines are not. Speech output is validated on macOS only, and speech input waits for Milestone B (see `docs/17-*`, `docs/19-architecture-decisions.md`). Everything shown on the boards is **simulated**, and the boards are labelled so.

## 1. Principles

1. **Opt-in listening.** The microphone opens only in Conversation or Push-to-talk mode, only after the OS permission is granted, and only while the indicator shows *Listening*.
2. **Never hear itself.** Speech output stops completely before the mic opens. Pressing the mic while Brahm is speaking stops speech first.
3. **Confirm results, not guesses.** "Snoozed until 1:30 PM" appears only after the Rust command succeeds and `occurrence_changed` arrives. Until then the panel says "Snoozing until 1:30 PM…".
4. **Buttons always work.** Every voice intent has a button and a key, in every state, including errors.
5. **Nothing leaves the device and nothing is kept.** Audio is never stored. Transcripts are memory-only unless *Keep transcripts* is on. Activity records the action ("Snoozed 30 min · by voice"), not the words.
6. **Ask, don't assume.** Ambiguous requests trigger a clarification with concrete options. Brahm never picks one silently.

## 2. Interaction modes

| Mode | When a reminder fires | Mic | Opt-in |
|---|---|---|---|
| **Conversation** | Speaks, then listens for up to N s (default 8, range 4–15), stopping early on silence if *Stop when I stop speaking* is on | Opens automatically after speech ends | Explicit choice in onboarding or Settings, plus OS permission |
| **Push-to-talk** | Speaks; listens only while the mic button or Space is held (or toggled) | User-initiated only | OS permission on first use |
| **Voice only** | Speaks; no mic button; buttons and keys only | Never | — |

The mode is set globally (Settings › Voice interaction) and can be overridden per reminder (Editor › Voice and follow-ups). If the mic permission is denied, Conversation and Push-to-talk behave as Voice only and show the *permission denied* state once per session, not on every reminder.

## 3. Session state machine

Rust owns the voice session. The UI renders `voice_state` events and sends commands; it never advances the state on its own.

```
                ┌──────────── voice_cancel / Esc ─────────────┐
                ▼                                              │
idle ──deliver──▶ speaking ──speech ends + mode=conversation──▶ listening
  ▲               │  │                                          │   │
  │               │  └─ mode=voiceOnly ──▶ idle (buttons shown)  │   └─ timer=0, no speech ─▶ timeout ─▶ idle
  │               │                                             │
  │       mic pressed (stop_speech) ───────────────▶ listening   ├─ end of utterance ─▶ transcribing
  │                                                              │                       │
  │                                                              │      no usable text ──┴─▶ error ─▶ idle
  │                                                              │                       │
  │                                              validating ◀────┴── text ──────────────┘
  │                                               │    │
  │              ambiguous / out of range ────────┘    └── valid intent ─▶ saving
  │                    ▼                                                    │
  │              clarification ──answer (voice or button)──▶ validating     ├─ write ok ─▶ confirmed ─(4 s / Undo)─▶ idle
  │                    │                                                    └─ write failed ─▶ error(saveFailed) ─▶ idle
  │                    └─ timeout ─▶ idle (nothing changed)
  │
  ├── muted                    (user turned voice input off: speaking still allowed, never listening)
  ├── permissionDenied         (OS refused mic: entered on voice_start, exits to idle with buttons)
  └── recognitionUnavailable   (no engine / failed to start: entered on voice_start, exits to idle)
```

`processing` is the umbrella visual for transcribing, validating and saving. It's also used when the UI can't tell which sub-step is running.

### State table

| State | Entered when | Mic | Visual (PulseRing) | Panel headline | Allowed user actions | Exits |
|---|---|---|---|---|---|---|
| idle | No session, or a session ended | off | idle | Reminder title | All buttons; mic (if mode allows) | `deliver` → speaking; `voice_start` → listening |
| speaking | A reminder or confirmation is being spoken | **off** | speaking | Title + quoted speech | Buttons; ⌘. stops speech; mic → stop then listen | Speech ends → listening (conversation) / idle |
| listening | Mic opened | **on** | listening (live level) | "Listening…" + hint + timer | Speak; Cancel (Esc); buttons still work | Utterance → transcribing; timer 0 → timeout; cancel → idle |
| transcribing | Audio captured, converting to text on device | off | processing | "'Remind me after 30 minutes.'" / "Turning speech into text on this device…" | Cancel | Text → validating; nothing usable → error |
| validating | Intent parsed; Rust checks rules (still due, within limits, quiet hours) | off | processing | "Snooze · 30 minutes" / "Checking…" | Cancel | Valid → saving; ambiguous → clarification; invalid → error(rule) |
| saving | Command sent to the single writer | off | processing | "Snoozing until 1:30 PM…" / "Writing the new time and cancelling 3 pending follow-ups." | none (Cancel hidden: a write in flight isn't cancellable) | ok → confirmed; failure → error(saveFailed) |
| processing | Generic busy (fallback) | off | processing | "Understanding…" | Cancel | as above |
| clarification | Two or more readings, or a missing value | off (until answered by voice) | clarification (?) | "Did you mean 5:00 PM today?" | Option buttons; say "yes"/"no"; Pick a time… | Answer → validating; timeout → idle |
| confirmed | `occurrence_changed` for this session's command | off | confirmed (✓) | "Snoozed until 1:30 PM" | Undo (4 s), Open reminder | 4 s (paused on hover/focus) → idle and panel closes |
| error | Recognition failed, rule rejected, or save failed | off | error (!) | "I didn't catch that" / "Couldn't save the snooze" | Try again; quick buttons; Done | Any action → idle / listening |
| timeout | Listening ended without speech | off | timeout (clock) | "No answer heard" | Snooze ▾, Done, Talk | → idle; follow-up schedule unchanged |
| muted | User disabled voice input (Settings or panel) | off | muted | Title; "Voice replies are off. Use the buttons or ⌘1–⌘3." | Buttons | Re-enable → idle |
| permissionDenied | OS denied mic on `voice_start` | off | permissionDenied | "Brahm can't use the microphone" | Open System Settings; Use buttons | → idle (buttons) |
| recognitionUnavailable | Engine missing, failed, or language unsupported | off | recognitionUnavailable | "Speech recognition isn't available" | Snooze ▾, Done, Details | → idle (buttons) |

### Invariants (test these)

- `micActive === true` only in `listening`. Any other combination is a bug: close the mic and log a diagnostic without user content.
- No state transition happens on an event whose `sessionId` isn't the current session (stale callback).
- `confirmed` happens only after a successful write for the same `sessionId` and occurrence `version`.
- A new reminder during a session is queued; it never pre-empts the session.
- Quiet hours: `deliver` doesn't speak. The reminder appears silently when quiet hours end, or speaks if high priority and allowed.
- Restart mid-session: the session is dropped, nothing is half-applied (the write is atomic), and the reminder is still due.

## 4. Labels (screen reader and VoiceStateLabel)

| State | Header label | Accessible name |
|---|---|---|
| idle | Mic off | Voice idle, microphone off |
| speaking | Mic off | Brahm is speaking |
| listening | ● Mic on · 6 s | Listening, microphone on, 6 seconds left |
| transcribing | Mic off | Transcribing |
| validating | Mic off | Checking your request |
| saving | Mic off | Saving |
| processing | Mic off | Processing |
| clarification | Mic off | Brahm needs clarification |
| confirmed | Mic off | Saved |
| error | Mic off | Didn't catch that (or the specific error) |
| timeout | Mic off | No answer heard |
| muted | Voice input off | Voice input off |
| permissionDenied | No mic access | Microphone access denied |
| recognitionUnavailable | Mic off | Speech recognition unavailable |

## 5. The reference conversation

Shown on the Conversation board (timings simulated).

| t | Speaker | Text | State | Panel |
|---|---|---|---|---|
| 0.0–3.1 s | Brahm | "It's time to solve your five DSA questions." | speaking | 01: title, quote, **Start now · Snooze ▾ · Done** |
| 3.4–5.6 s | — | (mic on, 8 s max) | listening | 02: "Listening…", "Say 'remind me in 30 minutes', 'done' or 'skip'.", timer, **Cancel esc** |
| 3.6 s | User | "Remind me after 30 minutes." | listening → transcribing | 03: the quote, "Turning speech into text on this device…" |
| ~5.8 s | — | intent `snooze { minutes: 30, occurrence: #4821 }` | validating | 04: "Snooze · 30 minutes", "Checking: this reminder is still due, 30 min is within limits, no quiet hours at 1:30 PM." |
| ~6.4 s | — | Rust command → SQLite write → event | saving | 05: "Snoozing until 1:30 PM…", "Writing the new time and cancelling 3 pending follow-ups." |
| 7.4 s | Brahm | "Sure, I'll remind you in 30 minutes." | confirmed (+ speaking the echo) | 06: ✓ "Snoozed until 1:30 PM", "Saved · 3 follow-ups cancelled", **Undo · Open reminder** |

The spoken confirmation starts only after the save succeeds. If the save fails, Brahm says "I couldn't save that. The reminder is still due." and shows the save-failed panel.

## 6. Understood phrases (initial grammar)

Local and rule-based first. The parser lives in Rust and is deterministic and testable with fixtures.

| Intent | Examples | Result |
|---|---|---|
| complete | "done", "I've done it", "finished", "mark it done" | Complete this occurrence |
| snooze | "remind me in 30 minutes", "after an hour", "later", "snooze" | Snooze; "later"/"snooze" use the default (10 min) |
| snooze to time | "remind me at 5", "this evening" | Clarify AM/PM if ambiguous |
| start | "start now", "okay", "let's go" | Mark started (P0: acts like Done unless *Start* is configured) |
| skip | "skip", "not today" | Skip this occurrence (asks "Skip just today's?") |
| reschedule | "move this to 5" | Clarification: only today's vs the series |
| cancel | "never mind", "cancel", "stop" | End the session; nothing changes |
| unknown | anything else | error: "I didn't catch that" plus quick buttons |

Limits are enforced in `validating`: snooze is between 1 min and 24 h, not past the next occurrence of the same series, and not into quiet hours unless allowed. A violation gives a clarification with the nearest valid options.

## 7. Proposed IPC

Proposed only; the shapes follow `docs/07` and `docs/19`.

```ts
// commands (validated in Rust, return Result)
voice_start(occurrenceId?: string): { sessionId: string }
voice_cancel(sessionId: string): void
stop_speech(): void
preview_voice(voiceId: string, rate: number): void
snooze(occurrenceId: string, minutes: number, expectedVersion: number): Occurrence
reschedule(occurrenceId: string, at: string, scope: 'occurrence' | 'series', expectedVersion: number): Occurrence
complete(occurrenceId: string, expectedVersion: number): Occurrence
skip(occurrenceId: string, expectedVersion: number): Occurrence
undo(actionId: string): Occurrence

// events
voice_state: {
  sessionId: string;
  state: VoiceState;
  micActive: boolean;          // from the platform adapter
  level?: number;              // 0..1, ~20 Hz max, listening only
  remainingMs?: number;        // listening only
  transcript?: { text: string; final: boolean };
  intent?: { kind: string; summary: string; options?: { label: string; value: unknown }[] };
  error?: { code: 'noSpeech' | 'notUnderstood' | 'ruleRejected' | 'saveFailed' | 'micDenied' | 'engineUnavailable' | 'engineFailed'; message: string };
}
occurrence_changed: { occurrence: Occurrence; cause: { sessionId?: string; actionId: string; by: 'voice' | 'button' | 'keyboard' | 'system' } }
panel_queue: { items: { id: string; title: string; dueAt: string; overdue: boolean }[] }
```

## 8. Copy rules

- Spoken lines are short, use the reminder's own words, and use no filler ("Sure, I'll remind you in 30 minutes." rather than "Okay! I have successfully snoozed…").
- Discreet speech replaces the title with "You have a reminder."
- Errors say what didn't happen ("Nothing was changed.") and what to do next.
- Never say "I heard you say" for low-confidence text. Show it and ask instead.
