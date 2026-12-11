# Accessibility specification

Target: **WCAG 2.2 AA** in both themes, with full keyboard operation and a visible, non-voice path for every voice action (AGENTS.md).

## 1. Non-negotiables

1. Every action reachable by voice is also reachable by a button **and** a key (table in §4).
2. Every interactive element is reachable with Tab or arrow keys, has a visible focus ring, and has an accessible name.
3. State is never shown by colour alone. Each semantic colour is paired with text, an icon, or a change of shape (see the PulseRing state table).
4. The microphone's status is always written as text ("Mic on" / "Mic off") next to the indicator.
5. Motion respects reduced-motion settings (MOTION-SPEC.md).
6. Text scales to 200% without loss of content or function. Layouts reflow; they don't clip.

## 2. Focus

- `:focus-visible { outline: 2px solid var(--color-focus-ring); outline-offset: 2px; }` on every focusable element. There is no `outline: none` without a replacement.
- Focus order follows the visual order: sidebar, then page header, then toolbar, then list.
- Lists use a **roving tabindex**: one Tab stop per list, with ↑/↓ inside it, Home/End, and type-ahead on titles.
- Dialogs trap focus. Initial focus goes to the first field (editor) or the least destructive button (confirm dialogs). Focus returns to the opener on close.
- The floating panel never takes focus by itself. ⌃⌥B / Ctrl Alt B focuses it, and focus lands on the primary action. Esc returns focus to the previously focused app.
- Skip link: "Skip to reminders", the first Tab stop in the main window.

## 3. Screen readers (VoiceOver, Narrator, Orca)

| Element | Semantics |
|---|---|
| Sidebar | `<nav aria-label="Primary">`; current item `aria-current="page"`; counts in the accessible name ("Today, 4 reminders") |
| Reminder groups | `<section aria-labelledby>` with an `<h2>` per group |
| ReminderRow | A list item with a check button ("Complete Solve five DSA questions, 1:00 PM"), the title as text, and a menu button ("More actions for …") |
| All Reminders | `<table>` with `<th scope="col">` and a `<th scope="row">` title |
| Command palette | Combobox and listbox pattern with `aria-activedescendant` |
| Switch | `role="switch"` and `aria-checked` |
| Segmented / mode cards | `role="radiogroup"` with radios |
| Toast | `role="status"` (polite); errors use `role="alert"` |
| Floating panel | `role="alertdialog"`; appearance is announced politely as "Reminder: {title}", without moving focus |
| VoiceStateLabel | `role="status"`, polite, atomic; errors are assertive |
| VoiceResponseTimer | `role="progressbar"` with `aria-valuetext`; announced once at 3 s |
| PulseRing / CapsuleWave | `aria-hidden` when a label is adjacent; otherwise `role="img"` with a state label |
| Loading regions | `aria-busy="true"`; the skeleton is hidden from AT |

Announcement rules for voice:
- Announce state *changes*, not ticks.
- Don't read Brahm's speech back to screen-reader users, because they already heard it. It stays available as text.
- Announce the user's final transcript once.
- When a screen reader is running, Brahm waits for its speech queue to finish before speaking, where the platform exposes this. Otherwise it delays speaking by 500 ms after showing the panel.

## 4. Voice ↔ keyboard ↔ button parity

| Intent | Voice | Button | Key (panel focused) | Key (main window) |
|---|---|---|---|---|
| Start / primary | "start now", "okay" | Start now | ↵ | — |
| Complete | "done" | Done | D | Space on row |
| Snooze default | "later", "snooze" | Snooze ▾, then 10 min | S, then 2 | S on row |
| Snooze N | "remind me in 30 minutes" | Snooze ▾, then 30 min | S, then 3 | S, then 3 |
| Snooze to a time | "remind me at 5" | Snooze ▾, then Pick a time… | S, then R | — |
| Reschedule | "move this to 5" | Reschedule (in menu) | R | ↵ (editor) |
| Skip | "skip" | Skip this occurrence (menu) | — (menu) | Row menu |
| Cancel listening | "never mind" | Cancel | Esc | — |
| Stop speech | — | ✕ / Stop | ⌘. / Ctrl . | ⌘. / Ctrl . |
| Talk | — | Mic button | Space (hold) | — |
| Next queued | — | › | ] | — |

## 5. Contrast (verified)

Ratios are computed by `tokens/build_tokens.py` using the WCAG 2.x relative-luminance formula. The report below is its exact output. Re-run it after any token change; `--check` fails CI-style if a required pair drops below its minimum.

| Theme | Foreground | Background | Ratio | Needs | Result | Note |
|---|---|---|---|---|---|---|
| dark | text `#FAFAFA` | bg-canvas `#0C0C0C` | 18.74 | 4.5 | pass | primary text |
| dark | text `#FAFAFA` | bg-floating `#1C1C1C` | 16.33 | 4.5 | pass | floating panel text |
| dark | text-secondary `#A1A1A1` | bg-canvas `#0C0C0C` | 7.57 | 4.5 | pass | secondary text |
| dark | text-secondary `#A1A1A1` | bg-floating `#1C1C1C` | 6.60 | 4.5 | pass |  |
| dark | text-secondary `#A1A1A1` | bg-selected `#292929` | 5.63 | 4.5 | pass | secondary on selected row |
| dark | text-muted `#858585` | bg-canvas `#0C0C0C` | 5.30 | 4.5 | pass | muted text |
| dark | text-muted `#858585` | bg-sidebar `#111111` | 5.12 | 4.5 | pass |  |
| dark | text-muted `#858585` | bg-surface `#161616` | 4.90 | 4.5 | pass |  |
| dark | text-muted `#858585` | bg-floating `#1C1C1C` | 4.62 | 4.5 | pass |  |
| dark | on-accent `#0C0C0C` | accent `#E5E5E5` | 15.53 | 4.5 | pass | primary button label |
| dark | focus-ring `#E5E5E5` | bg-canvas `#0C0C0C` | 15.53 | 3.0 | pass | focus indicator |
| dark | focus-ring `#E5E5E5` | bg-floating `#1C1C1C` | 13.53 | 3.0 | pass |  |
| dark | success `#8FD19E` | bg-floating `#1C1C1C` | 9.56 | 4.5 | pass | success text |
| dark | warning `#E0A84E` | bg-canvas `#0C0C0C` | 9.20 | 4.5 | pass | warning text |
| dark | danger `#F08A8A` | bg-floating `#1C1C1C` | 7.07 | 4.5 | pass | error text |
| dark | danger `#F08A8A` | danger-bg `#2A1717` | 7.06 | 4.5 | pass | error text on error fill |
| dark | text `#FAFAFA` | bg-selected `#292929` | 13.94 | 4.5 | pass | title on selected row |
| light | text `#171717` | bg-canvas `#FAFAFA` | 17.18 | 4.5 | pass | primary text |
| light | text-secondary `#525252` | bg-canvas `#FAFAFA` | 7.49 | 4.5 | pass | secondary text |
| light | text-secondary `#525252` | bg-selected `#E8E8E8` | 6.38 | 4.5 | pass | secondary on selected row |
| light | text-muted `#6B6B6B` | bg-canvas `#FAFAFA` | 5.11 | 4.5 | pass | muted text |
| light | text-muted `#6B6B6B` | bg-sidebar `#F4F4F4` | 4.85 | 4.5 | pass | muted on sidebar (reason for #6B6B6B) |
| light | text-muted `#6B6B6B` | bg-surface `#FFFFFF` | 5.33 | 4.5 | pass |  |
| light | text-muted `#6B6B6B` | bg-hover `#EEEEEE` | 4.59 | 4.5 | pass | muted on hover row |
| light | on-accent `#FFFFFF` | accent `#171717` | 17.93 | 4.5 | pass | primary button label |
| light | focus-ring `#171717` | bg-canvas `#FAFAFA` | 17.18 | 3.0 | pass | focus indicator |
| light | success `#1E7A3C` | bg-surface `#FFFFFF` | 5.38 | 4.5 | pass | success text |
| light | warning `#8A5A00` | warning-bg `#FFF8EA` | 5.61 | 4.5 | pass | warning text on warning fill |
| light | warning `#8A5A00` | bg-surface `#FFFFFF` | 5.93 | 4.5 | pass |  |
| light | danger `#B42318` | bg-surface `#FFFFFF` | 6.57 | 4.5 | pass | error text |
| light | danger-text-on-bg `#9B2C2C` | danger-bg `#FDF1F1` | 6.82 | 4.5 | pass | error text on error fill |
| light | text `#171717` | bg-selected `#E8E8E8` | 14.63 | 4.5 | pass | title on selected row |

Known failures (enforced as usage rules):

- dark: text-muted `#858585` on bg-selected `#292929` = 3.94. Never put muted text on a selected row: use text-secondary.
- dark: text-muted `#858585` on bg-hover `#242424` = 4.21. Hovered rows and menu items promote muted text to text-secondary.
- light: text-muted `#6B6B6B` on bg-selected `#E8E8E8` = 4.35. Never put muted text on a selected row: use text-secondary.

Informational (decorative or disabled, exempt from WCAG minimums):

- dark: border `#2B2B2B` on bg-canvas `#0C0C0C` = 1.38
- dark: border-strong `#404040` on bg-canvas `#0C0C0C` = 1.89
- dark: text-disabled `#5C5C5C` on bg-canvas `#0C0C0C` = 2.93
- light: border `#E5E5E5` on bg-surface `#FFFFFF` = 1.26
- light: border-strong `#D4D4D4` on bg-surface `#FFFFFF` = 1.48
- light: text-disabled `#A3A3A3` on bg-surface `#FFFFFF` = 2.52

**Rules that follow from this:**
- Muted text never appears on `bg-selected` (both themes) or `bg-hover` (dark). Rows promote muted metadata to `text-secondary` when hovered or selected.
- Borders are decorative (1.26–1.89:1). Every input also has a visible label and a filled `bg-surface` background, so its boundary isn't the only affordance (WCAG 1.4.11).
- The focus ring is 13.5–18:1 against every background.
- Disabled text is exempt, but disabled controls also lose their border and show a tooltip explaining why where useful ("Mic stays off while Brahm is speaking").
- **Increased contrast** (`prefers-contrast: more`, Windows Contrast themes): borders become `#6B6B6B`/`#8A8A8A` (dark) or `#8A8A8A`/`#6B6B6B` (light), and muted text uses the secondary value. Windows High Contrast (`forced-colors: active`): use system colours. The PulseRing uses `CanvasText` for ring and bars, `Highlight` for the listening ring, and keeps its glyphs.
- Semantic colours in **text** pass 4.5:1 against the surfaces they're used on. Badges always pair the colour with a word ("Overdue", "Not implemented").

## 6. Text size, zoom and density

- Base body size is 13 px, the desktop convention, so the floor matters: nothing interactive is smaller than 11 px, and 11 px is used only for keys and labels, never for sentences.
- Zoom (⌘+ / Ctrl +) scales the whole webview to 200%. At 200%, the window's effective layout width halves. The responsive rules in PLATFORM-SPEC (sidebar collapse below 960 px) take over, so nothing clips.
- Compact density reduces row heights (54 → 44, 48 → 40) but never reduces hit targets below 24×24 px.
- Times use tabular numbers so columns don't jitter.

## 7. Pointer targets

- Minimum 24×24 px (WCAG 2.5.8). Primary controls are 32–36 px tall.
- The row check button is visually 20 px with a 32 px hit area.
- Hover-only controls (`···`, the panel ✕) also appear on focus and are always present in the accessibility tree.

## 8. Permissions and privacy, accessibly

- The microphone permission is requested only after the user chooses a mic mode and presses Continue. The pre-prompt explains why in plain words (Onboarding step 3).
- Denied permission is a state, not an error loop. Brahm says it once per session and offers "Use buttons".

## 9. Testing checklist (for implementation)

- [ ] Every screen is operable with the keyboard only (macOS with Full Keyboard Access, and Windows).
- [ ] VoiceOver (macOS), Narrator (Windows) and Orca (Linux): complete, snooze and edit a reminder; answer the floating panel without a mouse.
- [ ] 200% zoom at 1120×760 and 800×600: no clipped text or controls.
- [ ] `prefers-reduced-motion` and the in-app toggle: no movement, and loops at rest.
- [ ] `prefers-contrast: more` and Windows Contrast themes.
- [ ] Automated: axe-core on every screen in both themes; `python3 design/tokens/build_tokens.py --check`.
- [ ] Voice parity: each row of §4 performed by voice, button and key.
