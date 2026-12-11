# Design handoff

Audience: Codex and other engineers who will build Brahm's production UI once Milestone A is approved.
Status: final design for review. Nothing has been implemented, and this document authorises no implementation.

## 1. What Brahm should feel like

A calm, exact, desktop-native tool that speaks a reminder, listens briefly when the user has opted in, and confirms only what was actually saved.

- **Obsidian × Silver × White.** Monochrome interface. Colour appears only for meaning: success (saved or completed), warning (overdue or needs attention), danger (error or destructive).
- **Geist and Geist Mono**, bundled locally. Mono is used only for keys, timings, intents and technical labels.
- **Dense but quiet.** Rows of 48–54 px, grouped lists rather than cards, and one primary action per view.
- **Two themes designed independently.** Light is not inverted dark: it has its own border, muted-text and semantic values (see `tokens/`).
- **Voice is visible and honest.** The microphone is on only while the Pulse Ring shows *Listening*, every voice action has a button and a key, and "Snoozed" appears only after the database write succeeds.

Rejected on purpose: purple and colourful gradients, glassmorphism, generic SaaS cards, decorative illustrations in empty states, and showing unbuilt integrations as working.

## 2. Decisions this handoff locks

| Area | Decision | Where |
|---|---|---|
| Primary voice indicator | **Pulse Ring**: a 48-unit circle, a five-bar wave, and a rotating arc while active | VoiceIndicators, COMPONENT-SPECIFICATIONS §PulseRing |
| Compact voice indicator | **Capsule Wave**: a 46×20 pill with six bars, used in rows, the palette, the tray flyout and inline text | VoiceIndicators |
| Explored and rejected | Orbital Wave (the orbit dot gets lost below 24 px), Dot + Wave (looks like a recording light) | VoiceIndicators comparison table |
| Floating reminder | One 440 px non-activating panel, never more than one window. Menus and rescheduling open inside it, and extra reminders queue inside it ("1 of 3") | FloatingStates, FloatingMore, ConvPanel |
| Confirmation | A success ring and check, shown only after the `occurrence_changed` event for a successful save. Undo stays available for 4 s | Conversation frame 06 |
| Interaction modes | Conversation (opt-in, after mic permission), Push-to-talk, Voice only. Each can be set globally and per reminder | Settings · Voice interaction, Onboarding step 3 |
| Create vs edit | Create shows title, date and time, with everything else behind *More options*. Edit asks whether a time change applies to this occurrence or the series. Snooze never edits the schedule | CreateReminder, Editor |
| Integrations | Only Apple Reminders (macOS, read-only, permission-gated) is designed as possible. Google Calendar, Google Tasks, Todoist, Microsoft To Do and Outlook show *Not implemented* | Integrations |
| Platform chrome | macOS: overlay title bar with native traffic lights. Windows: native title bar and caption buttons, never traffic lights. Linux: native decorations | Platforms, PLATFORM-SPEC |
| Window size | Minimum 800×600, default 1120×760. The sidebar collapses to 60 px below 960 px of window width | PLATFORM-SPEC §Responsive |
| Muted text | Light-theme muted is `#6B6B6B` (changed from `#737373`, which measured 4.31:1 on the sidebar). Muted text never sits on selected or hovered rows | ACCESSIBILITY-SPEC §Contrast |

## 3. Source of truth, in priority order

1. The `.md` specs in this folder. They're written to be unambiguous and win over any board detail.
2. `tokens/design-tokens.json`. Never hard-code a colour, size or duration that has a token.
3. The prototype boards in `prototype/canvas/` and their screenshots, for layout, density and visual tone.
4. The older `docs/05-design-system.md` and `docs/06-screen-specifications.md` predate this direction (they use a sage palette). Where they conflict, this folder wins. Updating them is a follow-up task, not done here.

## 4. Suggested build order (after approval)

This follows the existing milestones. Each step should be shippable and testable on its own.

1. **Tokens and primitives.** Import `design-tokens.css`. Build Button, IconButton, Input, Switch, Segmented, Checkbox, Radio, Kbd, Badge, Tooltip, Menu and Dialog, each with every state on the ComponentStates board.
2. **Shell.** AppShell, Sidebar (expanded and collapsed), PageHeader, platform title-bar handling, focus management and theme switching.
3. **Lists.** ReminderRow, ReminderGroup, ReminderTable and the empty, loading, error and offline states. Then the Today, Upcoming, All Reminders, Completed and Activity screens, wired to typed IPC with mock data first.
4. **Editing.** ReminderEditor in create and edit modes with validation, and the occurrence-vs-series scope dialog.
5. **Command palette.**
6. **Settings** (8 sections) and **Integrations** (status rows only).
7. **Tray / menu bar**, then the **floating panel** with button-only flows (Voice only mode).
8. **Voice components** (PulseRing, CapsuleWave, VoiceIndicator, VoiceStateLabel, VoiceTranscript, MicrophoneControl, VoiceResponseTimer), driven by a simulated `voice_state` stream. Only then connect real speech output, and then input once Milestone B picks an engine.
9. **Onboarding.**

## 5. Contracts the UI depends on (proposed, not implemented)

Defined in full in [VOICE-INTERACTION-SPEC.md §7](VOICE-INTERACTION-SPEC.md#7-proposed-ipc). In short:

- The UI never changes reminder state itself. It sends a typed command (for example `snooze(occurrenceId, minutes, expectedVersion)`) and renders the `occurrence_changed` event that comes back.
- Rust owns the voice session and emits `voice_state { sessionId, state, micActive, level?, transcript?, intent?, error? }`. The UI ignores events whose `sessionId` isn't current, which handles stale callbacks.
- `micActive` comes from the platform adapter, not from the UI state, so the Listening visual can't drift from the real microphone.

## 6. What was verified, and how

| Check | Method | Result |
|---|---|---|
| All 23 boards render | Local preview runtime (`prototype/canvas/support.js`) in headless Chromium via Playwright; full-size screenshot of each board | All render. No unresolved `{{ }}` template holes, and no text outside board bounds |
| Visual review | Every screenshot inspected | Two issues fixed; see §7 |
| Responsive | 7 page boards × 5 window sizes (800×600, 1024×768, 1120×760, 1440×900, 1920×1080): measured for horizontal overflow and wrapping, and screenshotted | No horizontal overflow after the fixes in §7. At 800×600, pages scroll vertically by 0–50 px, as specified |
| Contrast | `build_tokens.py` computes WCAG 2.x ratios for 32 required pairs | All pass. Three known sub-4.5 pairs are enforced as usage rules |
| SVG assets | 90 files parsed as XML and rendered on a preview page | All valid and all load. Two legibility issues fixed; see §7 |

**Not verified:**
- Real Tauri windows.
- Real OS menu bars and tray areas.
- Windows and Linux rendering.
- 125%, 150% and 200% scaling on real displays.
- VoiceOver, Narrator and Orca.
- Real microphone and speech engines.

The prototype's preview runtime is a reimplementation of the canvas format made for this export. It renders the boards faithfully, but it is not the canvas tool itself.

## 7. Issues found in this review and fixed

1. **Pages didn't fill tall windows.** At 1920×1080 the page shell stopped at 760 px and the sidebar ended mid-window. Shells now use `min-height: 100vh`.
2. **Rows stretched across very wide windows.** At 1920 px, rows were about 1630 px wide and times were far from titles. Content is now capped at 1040 px (Settings 840, Integrations 900), left-aligned after the sidebar.
3. **All Reminders table wrapped at 800 px.** "Today 1:00 PM" broke onto two lines and the source column squeezed the title. Date cells no longer wrap, titles truncate with an ellipsis (full title in a tooltip and accessible name), and the Source column hides below 960 px of window width.
4. **Dark muted text on hover rows measured 4.21:1.** This is now an enforced rule: hovered rows and menu items promote muted text to secondary.
5. **Muted and recognition-unavailable voice states were too faint** in the light theme, and identical to each other. Light muted opacity is now 0.8. Unavailable has a dashed ring at full opacity.
6. **The menu-bar attention badge collided with the ring** at 18 pt. The ring is now knocked out around the badge.

7. **The Settings · Voice interaction board's section list left out Appearance**, which the all-sections board includes. Added it, so both boards list all eight sections in the same order.

Fixes 1–3 and 7 were applied to the prototype boards and synced back to the original canvas.

## 8. Owner-approved decisions (2026-12-12)

The product owner approved these decisions from this handoff. They are no longer open:

| Decision | Approved value | Spec |
|---|---|---|
| Window dimensions | Minimum 800×600, default 1120×760 | PLATFORM-SPEC §2 |
| Sidebar breakpoint | Collapses to 60 px below 960 px of window width | PLATFORM-SPEC §3 |
| Content width | Maximum 1040 px (Settings 840, Integrations 900), left-aligned | PLATFORM-SPEC §3 |
| Reduced motion | Removes movement and keeps short fades of 120 ms or less | MOTION-SPEC |
| Confirmation ring | Semantic success ring and check (`success-ring` / `success`) | COMPONENT-SPECIFICATIONS §1, §8 |

## 9. Open decisions (owner to decide)

| # | Question | Recommendation |
|---|---|---|
| D1 | Speech-recognition engine (Milestone B) | Keep `[ENGINE]` placeholders until chosen. The UI already handles the *unavailable* state |
| D2 | Hindi and Hinglish recognition | Show only the languages that were tested |
| D3 | Floating panel shortcut collision (⌃⌥B / Ctrl Alt B) | Make it user-rebindable in Settings › General, and detect conflicts |
| D4 | Linux Wayland floating panel (no guaranteed always-on-top) | Fall back to a system notification with action buttons |
| D5 | Whether "Stay silent in meetings" ships | Design shows it as *unsupported on this Mac*. Keep it hidden unless a reliable camera-or-mic-in-use signal exists |
| D6 | App icon | The concepts in `assets/brand/` are directional. Commission a final icon and outline the wordmark |
| D7 | Theme default | Follow the system. Boards show dark as the brand-forward default |

## 10. Scope guard

Out of scope for this handoff, and not to be inferred from it:
- Rust implementation, the scheduler, database or speech services.
- External integrations beyond the status UI.
- P1 and P2 features.

Boards labelled *DESIGN PREVIEW* or *dev-only* (the voice indicator exploration) are not production screens.
