# Component specifications

Sections 1–8 specify the eight voice components in full. Section 9 covers the other components more briefly, with their visual states defined on the ComponentStates board. Props are written as TypeScript for React. They're a proposed API, and no code exists yet.

Shared voice types used throughout:

```ts
type VoiceState =
  | 'idle' | 'speaking' | 'listening' | 'transcribing' | 'validating' | 'saving'
  | 'processing' | 'clarification' | 'confirmed' | 'error' | 'timeout'
  | 'muted' | 'permissionDenied' | 'recognitionUnavailable';

type InteractionMode = 'conversation' | 'pushToTalk' | 'voiceOnly';
type Theme = 'dark' | 'light';
```

`transcribing`, `validating` and `saving` are sub-steps that share the *processing* visual. They have their own labels, because users need to know whether Brahm is still listening, thinking or writing.

---

## 1. PulseRing

The primary voice indicator, used in the floating panel, onboarding, the Today next-up strip and the voice preview.

**Anatomy** (viewBox 0 0 48 48, scales uniformly):
1. **Disc**: circle r 22.5, fill `bg-canvas` (dark) or `bg-surface` (light), stroke = ring colour, stroke-width 1.25.
2. **Arc** (active states only): the same circle, no fill, stroke `accent`, width 1.5, `stroke-dasharray: 26 115`, round caps. It rotates around (24, 24).
3. **Bars**: five rects, 3 wide, rx 1.5. x = 13 / 18 / 23 / 28 / 33, heights 8 / 16 / 24 / 16 / 8, vertically centred (y = 20 / 16 / 12 / 16 / 20). Each scales on Y around its own centre.
4. **Glyph** (replaces or overlays the bars): check `M17 24.5l4.5 4.5 9.5-10` (2.2 stroke) · alert `M24 17v8M24 30.5v.5` (2.4) · slash `M14 14l20 20` (1.6) · question · clock. Exact paths are in `assets/generate_assets.py`.

**Sizes**

| Name | px | Ring stroke (in viewBox units) | Use |
|---|---|---|---|
| xs | 16 | 3 | Inline text, tray flyout |
| s | 24 | 2.4 | Rows, palette |
| m | 40 | 1.6 | Floating panel (shown at 40–48) |
| l | 72 | 1.25 | Expanded listening panel |
| xl | 112 | 1 | Onboarding step 1, voice preview |

Strokes are thicker at small sizes so the ring stays at least 1 device pixel at 16 px.

**States → visuals.** Static SVGs for every state, in both themes, are in `assets/voice/states/`.

| State | Ring (dark / light) | Bars | Arc | Glyph | Motion |
|---|---|---|---|---|---|
| idle | `#2B2B2B` / `#D4D4D4` | `#5A5A5A` / `#A3A3A3`, static | — | — | none |
| speaking | `#404040` / `#A3A3A3` | `accent`, wave 1.3 s | 4 s | — | bars + arc |
| listening | `#A1A1A1` / `#171717` | `text`, wave 0.55 s, or live level | 4 s | — | bars + arc |
| transcribing · validating · saving · processing | `#404040` / `#A3A3A3` | `text-secondary`, opacity pulse 1.4 s | 1.6 s | — | pulse + arc |
| clarification | `#A1A1A1` / `#171717` | hidden | — | question, `accent` | none |
| confirmed | `success-ring` | hidden | — | check, `success` | check draw 200 ms |
| error | `danger-ring` | hidden | — | alert, `danger` | none |
| timeout | idle ring | hidden | — | clock, `text-secondary` | none |
| muted | idle ring, group opacity 0.55 / 0.8 | idle | — | slash, `text-secondary` | none |
| permissionDenied | `danger-ring` | idle | — | slash, `danger` | none |
| recognitionUnavailable | `#404040` / `#A3A3A3`, **dashed 3 3** | idle | — | slash, `text-secondary` | none |

**Props**

```ts
interface PulseRingProps {
  state: VoiceState;
  size?: 'xs' | 's' | 'm' | 'l' | 'xl' | number; // default 'm'
  level?: number;          // 0..1, live mic level; only honoured when state === 'listening'
  theme?: Theme;           // default: inherited from CSS variables
  decorative?: boolean;    // true when a VoiceStateLabel next to it already announces the state
  className?: string;
}
```

**Behaviour**
- In `listening`, with `level` present, bar heights are `base × (0.4 + 0.6 × smoothedLevel)`. Smoothing: 80 ms attack, 200 ms release, with per-bar weights 0.6 / 0.85 / 1 / 0.85 / 0.6. Without `level`, the synthetic wave plays. The prototype always uses the synthetic wave and is labelled as simulated.
- State changes cross-fade glyphs and bars over `duration-voice-state` (200 ms). The arc never jumps: it keeps its angle across speaking → listening → processing.
- It's never interactive; it never receives focus.

**Accessibility**
- Not decorative: `role="img"` with `aria-label` from the label table in VOICE-INTERACTION-SPEC §4 (for example "Listening, microphone on").
- Decorative (the usual case inside the panel): `aria-hidden="true"`. VoiceStateLabel carries the announcement.
- Meaning never relies on colour alone. Each state differs by glyph, motion or ring style as well as colour.

**Responsive**: size is chosen by its container. It never scales with text size, but its container grows with text.

**Reduced motion**: bars static at their base heights, and the arc rests at −60° (the 2 o'clock position). `listening` is still distinct, through its brighter ring and bars and the "Listening" label. A live level, when present, updates bar heights in steps without easing.

**Errors**: an unknown state renders `idle` and logs a dev warning (no user content). If `level` is NaN or outside 0..1, it's clamped.

---

## 2. CapsuleWave

The compact indicator: a 46×20 pill (viewBox 0 12 48 24) with six 2 px bars. Used in table rows, the command palette, the Windows tray flyout, the Settings preview row and inline "Speaking · '…'" captions.

- **Anatomy**: rect x 1, y 14, 46×20, rx 10, 1 px ring stroke. Bars at x = 10/15/20/25/30/35, heights 5/10/12/8/11/6. Glyphs are scaled versions of the PulseRing glyphs.
- **Sizes**: height 16, 20 (default) or 24. Width = height × 2.3.
- **States**: the same table as PulseRing, except there is no arc. Activity is shown by the bars only, and `listening` gets the brightest ring.
- **Props**: `{ state: VoiceState; height?: 16 | 20 | 24; level?: number; decorative?: boolean }`.
- **Accessibility, motion and errors**: as PulseRing.
- **Variant `inline`**: a capsule followed by a caption in 12 px `text-secondary` ("Speaking · 'It's time for your DSA practice.'"). The caption truncates at one line with an ellipsis. The full text is in `title` and the accessible name.

---

## 3. VoiceIndicator

A wrapper that picks PulseRing or CapsuleWave for its context, so screens never choose the shape themselves.

```ts
interface VoiceIndicatorProps {
  state: VoiceState;
  context: 'panel' | 'panelExpanded' | 'onboarding' | 'row' | 'palette' | 'tray' | 'inline';
  level?: number;
  label?: 'none' | 'visible' | 'srOnly'; // default 'srOnly'
}
```

| Context | Renders | Size |
|---|---|---|
| panel | PulseRing | 48 (m) |
| panelExpanded | PulseRing | 72 (l) |
| onboarding | PulseRing | 112 (xl) |
| row, palette | CapsuleWave | 20 |
| tray, inline | CapsuleWave | 16 |

- With `label: 'visible'`, it renders a VoiceStateLabel to the right (gap 8). With `'srOnly'`, it adds a visually hidden label.
- Responsive: in `panel` below 400 px of panel width, the ring drops to 40 px.

---

## 4. VoiceStateLabel

The words that say what voice is doing. It's the accessible source of truth for the state.

- **Anatomy**: an optional status dot (6 px, `text` when the mic is live, `border-strong` otherwise) and a label in 12 px.
  - Mic on: "Mic on", 500 weight, `text`.
  - Otherwise: `text-muted`.
  - Errors: `danger`.
- **Placement**: top-right of the floating panel header ("● Mic on" / "Mic off" / "No mic access" / "Voice input off"), and under the ring in onboarding.
- **Copy**: the label table in VOICE-INTERACTION-SPEC §4. Labels are short, present-tense and never technical.

```ts
interface VoiceStateLabelProps {
  state: VoiceState;
  micActive: boolean;            // from the platform adapter, never inferred
  remainingSeconds?: number;     // listening only → "Mic on · 6 s"
  variant?: 'header' | 'caption';
  announce?: boolean;            // default true
}
```

- **Accessibility**: it's a `role="status"` region with `aria-live="polite"` and `aria-atomic="true"`. It announces on state *change*, not on every second of the countdown. The countdown is announced once at 3 s left ("3 seconds left"). Errors use `aria-live="assertive"`.
- **Rule**: if `micActive` is true, the label must say "Mic on" whatever `state` says. If `micActive` is false while `state === 'listening'`, show "Starting microphone…" and treat it as a bug to log.

---

## 5. VoiceTranscript

Shows what Brahm said and what it heard, in the panel and on the Conversation board.

- **Anatomy**: a speaker line (12 px `text-muted`: "Brahm · 0.0 s", "You · 3.6 s") over a quote. Brahm's lines sit on `bg-surface`, left-aligned. The user's lines are on `accent`-tinted `bg-selected` (dark) or `bg-hover` (light) and right-aligned in the expanded view. In the compact panel, only the latest line shows, as "You said · 'Remind me after 30 minutes.'"
- **Partial results**: shown in `text-secondary` italic with a trailing caret, replaced in place. Final text is in `text`.
- **Intent chip** (optional, debug/preview only): `INTENT snooze { minutes: 30 }` in Geist Mono 11, in a `bg-surface` chip. Production shows the human summary instead ("Snooze · 30 minutes").

```ts
interface VoiceTranscriptProps {
  lines: { speaker: 'brahm' | 'user'; text: string; final: boolean; atMs?: number }[];
  layout: 'compact' | 'expanded';
  maxLines?: number;           // compact default 1, expanded default 3
  showTimings?: boolean;       // design preview only
}
```

- **Overflow**: each line clamps to 2 lines in compact and 4 in expanded, with an ellipsis. Older lines scroll out (expanded) or are dropped (compact).
- **Privacy**: text exists only in memory for the session. It's never logged, and it's persisted only if *Keep transcripts* is on.
- **Accessibility**:
  - The user's final transcript is announced once ("You said: remind me after 30 minutes").
  - Partials are not announced.
  - Brahm's spoken lines aren't re-announced to screen readers, because the speech already played. They're available as text.

---

## 6. MicrophoneControl

The visible path for voice input. It exists in every mode where input is possible, so voice is never the only way.

- **Anatomy**: a 32×32 round icon button (mic glyph) in the panel footer's right corner. In Push-to-talk it's a 36 px button with the label "Hold to talk", or "Talk" when toggle mode is chosen.
- **States**:

| State | Visual | Label (aria) |
|---|---|---|
| available | ghost button, mic glyph `text-secondary` | "Start talking" |
| hover / pressed / focus | standard button states | — |
| listening | filled `accent`, glyph `on-accent`, 2 px ring pulse | "Stop listening" |
| disabled (Brahm speaking) | 40% opacity, tooltip "Mic stays off while Brahm is speaking." | "Microphone unavailable while Brahm speaks" |
| muted (user turned voice input off) | slash glyph | "Voice input is off" |
| denied | slash glyph in `danger`; click opens an explanation with **Open System Settings** | "Microphone access denied" |
| unavailable | hidden; the panel shows buttons only | — |

```ts
interface MicrophoneControlProps {
  mode: InteractionMode;
  state: 'available' | 'listening' | 'disabled' | 'muted' | 'denied' | 'unavailable';
  holdToTalk?: boolean;      // push-to-talk behaviour, default true
  onStart(): void;           // → voice_start
  onStop(): void;            // → voice_cancel (or end of utterance)
}
```

- **Keyboard**: Space when the panel is focused. Hold-to-talk holds while the key is down; toggle mode starts and stops on presses. Global ⌃⌥Space / Ctrl Alt Space is an optional shortcut, off by default.
- **Behaviour**:
  - Press during `speaking` stops speech first (`stop_speech`), then opens the mic once audio output has stopped, because Brahm must never hear itself.
  - Releasing before 300 ms is treated as a tap, which toggles in toggle mode or is ignored in hold mode with the hint "Hold to talk".
- **Errors**: a failed start returns an error state, and the control shows "Couldn't start the microphone" with **Try again**.

---

## 7. VoiceResponseTimer

Shows how long Brahm will keep listening. Visible only while the mic is live.

- **Anatomy**: a 3 px track (`border`) with a fill in `accent` that shrinks from right to left, and a right-aligned caption, "5 s left", 12 px tabular `text-secondary`.
- **Placement**: under the listening text in the panel (FloatingStates 02, Conversation 02).

```ts
interface VoiceResponseTimerProps {
  totalMs: number;         // from Settings (4–15 s, default 8 s)
  remainingMs: number;     // from voice_state events; UI interpolates between events
  stopsOnSilence?: boolean;// caption adds "· stops on silence"
  paused?: boolean;        // e.g. while the user is speaking with "stop when I stop speaking"
}
```

- **Behaviour**:
  - The fill animates linearly between events. If an event disagrees by more than 250 ms, snap to it.
  - When the user starts speaking, the timer pauses and shows "Listening…", because there's no countdown while the user is talking.
  - At 0 the mic closes, and the state becomes `timeout` or `transcribing`.
- **Accessibility**: `role="progressbar"`, `aria-label="Listening time left"`, `aria-valuemin=0`, `aria-valuemax=totalSeconds`, `aria-valuenow` (whole seconds), `aria-valuetext="5 seconds left"`. Announced once at 3 s.
- **Reduced motion**: the bar updates once per second in steps.

---

## 8. FloatingReminder

Brahm's most important surface: the panel that appears when a reminder fires. Boards: FloatingStates, FloatingMore, Conversation, ConvPanel.

**Window**:
- A separate always-on-top, non-activating panel window, 440 px wide (min 400, max 460), with height following content (min about 150, max 420 before the content scrolls).
- macOS: top-right of the active display, 16 px from the menu bar and the edge.
- Windows: bottom-right above the taskbar, 16 px inset.
- It never steals focus. The global shortcut ⌃⌥B / Ctrl Alt B focuses it for the keyboard.
- One panel at a time. Additional reminders queue inside it.

**Anatomy** (radius 18, padding 16, gap 12, `bg-floating`, 1 px border, shadow `floating`):

1. **Header row**, 12 px:
   - "Brahm · 1:00 PM", plus "· {title}" when the body shows something else.
   - Right side: a queue pager ("‹ 1 of 3 ›") and the VoiceStateLabel ("● Mic on" / "Mic off").
   - A close ✕ appears on hover or focus.
2. **Body row**, gap 14:
   - VoiceIndicator (panel).
   - Title, 15/600: the reminder, or the state headline ("Listening…", "Snoozed until 1:30 PM").
   - Supporting line, 13 px `text-secondary`: the spoken text, a hint, or the result.
3. **Optional**: VoiceTranscript (compact), an intent summary chip, VoiceResponseTimer.
4. **Action row**:
   - Up to 3 buttons, 32 px, with the primary first.
   - MicrophoneControl at the far right in Conversation and Push-to-talk.
   - A tertiary line in 11 px `text-muted` ("Mic stays off while Brahm is speaking.").

**Border emphasis**: the default is `border`. While the mic is live it's `#5A5A5A` (dark) or `text` (light), so the panel's edge says "listening". Confirmed uses success, `#2E4A35` (dark) or `success-ring` (light).

**Variants and states.** Copy is in VOICE-INTERACTION-SPEC §5.

| Variant | Contents | Board |
|---|---|---|
| compact · speaking | Title, spoken quote, **Start now · Snooze ▾ · Done**, mic | FloatingStates 01, Conversation 01 |
| expanded · listening | l-size ring, "Listening…", hint, timer, **Cancel esc** | FloatingStates 02, Conversation 02 |
| transcribing / processing | "You said …", intent summary, "Saving…" | FloatingStates 03, Conversation 03–05 |
| clarification | "You said 'Move this to five.'" · "Did you mean 5:00 PM today?" · **5:00 PM today · 5:00 AM tomorrow · Pick a time…** · "Or say 'yes' or 'no'" | FloatingStates 04 |
| confirmed | Check ring, "Snoozed until 1:30 PM", spoken echo, "3 follow-ups cancelled", **Undo · Open reminder**, auto-closes in 4 s (paused on hover or focus) | FloatingStates 05, Conversation 06 |
| error (recognition) | "I didn't catch that" · "Nothing was changed." · **Try again · 10 min · 30 min · 1 hour · Done** | FloatingStates 06 |
| timeout | "No answer heard" · "Nothing changed. Brahm will follow up at 1:10 PM (1 of 3)." · **Snooze ▾ · Done · Talk** | Conversation edge |
| muted | Normal title; "Voice replies are off. Use the buttons or ⌘1–⌘3." | Conversation edge |
| permission denied | "Brahm can't use the microphone" · platform path · **Open System Settings · Use buttons** | Conversation edge |
| recognition unavailable | "Speech recognition isn't available" · reason · **Snooze ▾ · Done · Details** | Conversation edge |
| snooze menu | Inline list: 5 min ¹ · 10 min ² (default) · 30 min ³ · 1 hour ⁴ · This evening 6:00 PM ⁵ · Pick a time… R. Footer: "Snoozing moves only this occurrence." | FloatingMore |
| reschedule | Day and time fields; radio *Only today's* / *Every weekday from now on*; **Back · Move to 5:00 PM** | FloatingMore |
| save failed | "Couldn't save the snooze" · "The reminder is still due now. Your data is safe." · **Try again · Open Brahm** | FloatingMore |
| dismissed pill | After Esc or ✕: a 32 px pill, "DSA questions · still due · **Show**", for 10 s, then a dot on the menu-bar icon. Follow-ups continue | FloatingMore |
| multiple pending | "1 of 3" pager; others listed below as rows; **Snooze all 3 for 10 min**. The others wait their turn and are spoken one at a time | FloatingMore |

```ts
interface FloatingReminderProps {
  occurrence: { id: string; title: string; dueAt: string; version: number; readOnly: boolean };
  voice: { state: VoiceState; micActive: boolean; level?: number; remainingMs?: number;
           transcript?: VoiceTranscriptProps['lines']; intentSummary?: string; error?: VoiceError };
  mode: InteractionMode;
  queue: { index: number; total: number; items: { id: string; title: string; dueAt: string; overdue: boolean }[] };
  view: 'compact' | 'expanded' | 'snoozeMenu' | 'reschedule';
  onAction(a: 'start' | 'done' | 'snooze' | 'reschedule' | 'undo' | 'open' | 'dismiss' | 'retry', arg?: unknown): void;
}
```

**Keyboard** (when the panel is focused):
- ↵ primary action
- D Done
- S Snooze menu, then 1–5 picks and R is *Pick a time…*
- R Reschedule
- Space hold to talk
- [ / ] previous / next queued reminder
- Esc hides the panel and keeps the reminder due
- ⌘. / Ctrl . stops speech

On Windows, ⌘ is Ctrl throughout. Tab cycles through the actions. Focus starts on the primary action when the panel gains focus.

**Accessibility**:
- `role="alertdialog"`, `aria-labelledby` the title, `aria-describedby` the supporting line.
- On appearance, VoiceOver and Narrator announce "Reminder: {title}" through a polite live region, without moving focus.
- All controls are at least 24×24 px.

**Responsive**:
- The panel never widens beyond 460. At 200% text, it grows taller and the action row wraps to two lines.
- When content passes 420 px of height, the body scrolls and the header and actions stay fixed.

**Errors and races**:
- Actions send commands with `expectedVersion`. If the reminder changed elsewhere, show "This reminder changed" and refresh the panel.
- A second reminder arriving mid-conversation joins the queue. It never interrupts the active session.
- Read-only (imported) occurrences hide Reschedule.

---

## 9. Other components

All visual states are drawn on ComponentStates (`21-ComponentStates.png`).

| Component | Key props | Notes |
|---|---|---|
| AppShell | `platform`, `sidebarCollapsed` | Owns title-bar inset (macOS 28 px overlay area; Windows native) and the main scroll container |
| Sidebar | `active`, `collapsed`, `platform`, `counts` | Prototype: `Sidebar.dc.html` (props `active`, `dark`, `platform`). Nav row 34 px, icon 16, gap 10, radius 8. Selected: `bg-selected`, text 500; Windows adds a 3 px left indicator |
| PageHeader | `eyebrow`, `title`, `actions` | Eyebrow 12 `text-muted`; title 28/600 −0.02em |
| ReminderRow | `occurrence`, `selected`, `pending`, `readOnly` | 48–54 px; check button 20 px; title 14/500; meta 12 `text-muted`; source label; time 14 tabular, right; `···` menu on hover/focus. States: default, hover, selected, focused, completing → saved, disabled |
| ReminderTable | `rows`, `sort`, `selection` | Plain `<table>`, `<th scope="row">` for titles |
| Button | `variant: primary \| secondary \| ghost \| danger`, `size: 28 \| 32 \| 36`, `loading`, `kbd` | Radius 8, padding 0 12, 13/500. Loading keeps width, shows spinner + "Saving…" |
| IconButton | `label` (required), `size` | Always has `aria-label` and a tooltip |
| Input / TextField | `label`, `error`, `description` | 36 px, radius 8, `bg-surface`, error border `danger` + message below |
| Switch | `checked`, `disabled` | 32×18, `role="switch"` |
| Segmented | `options`, `value` | `role="radiogroup"`; arrow keys move |
| Checkbox / Radio | — | 16 px; native semantics |
| Badge / StatusBadge | `tone: neutral \| warning \| danger \| success` | 11 px, radius 5, 1 px border; text always present |
| SourceLabel | `source`, `readOnly` | "Brahm", "Apple Reminders"; read-only adds "· read-only" |
| Menu / ContextMenu | `items` | 220–260 px, radius 10, items 30 px radius 6, `role="menu"`, type-ahead |
| Dialog | `size: sm \| md`, `title` | Radius 14, focus trapped, Esc closes, returns focus to opener |
| Toast | `message`, `action`, `durationMs` | Bottom centre, 4 s, pauses on hover/focus, `role="status"` |
| CommandPalette | `commands`, `onRun` | Combobox + listbox ARIA (Screen spec §8) |
| SettingsRow | `label`, `description`, `control` | 48–52 px rows in a group |
| IntegrationRow | `status` | See Screen spec §9 |
| Skeleton | `lines` | Appears after 300 ms; `aria-busy` on the region |
| EmptyState | `title`, `body`, `action` | Text only, no illustration |
| Kbd | `keys` | Geist Mono 11, `text-muted`; platform-aware (⌘ vs Ctrl) |
