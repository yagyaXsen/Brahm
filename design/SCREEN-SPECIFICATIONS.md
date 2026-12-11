# Screen specifications

Every screen in Brahm, with its prototype board and screenshot. Token names refer to `tokens/design-tokens.css` without the `--color-` / `--size-` prefix (for example `text-muted` means `var(--color-text-muted)`). Component names refer to [COMPONENT-SPECIFICATIONS.md](COMPONENT-SPECIFICATIONS.md).

Content in the boards (reminder names, times, "Friday, 11 December") is sample data.

## 0. Shared layout

```
┌──────────────┬─────────────────────────────────────────────┐
│ Sidebar 224  │ main (scrolls)                              │
│  brand       │  padding 40 top · 32 sides · 32 bottom      │
│  search ⌘K   │  max-width content-max (1040), left-aligned │
│  Personal    │  PageHeader: eyebrow 12 · title 28/600      │
│  Workspace   │              actions right                  │
│  ...         │  body: groups of ReminderRow                │
│  status card │                                             │
└──────────────┴─────────────────────────────────────────────┘
```

- **Sidebar.** Width `sidebar` (224). It doesn't scroll unless the window is shorter than its content. The status card is pinned to the bottom.
  - Groups: *Personal* (Today, Upcoming, All Reminders, Completed) and *Workspace* (Activity, Integrations, Settings).
  - Counts are right-aligned, tabular, `text-muted`; selected rows use `text-secondary`.
- **Main.** Scrolls on its own. The page header doesn't stick. Section headers inside long lists do stick (`z-sticky`) with a `bg-canvas` background.
- **Collapsed sidebar** (window narrower than 960 px, or chosen by the user): 60 px, icons only. Each item has a tooltip and `aria-label`. Counts become a 6 px dot when they're greater than 0. Shown on the Integrations board.
- **Window title.** "Brahm — {Screen}" (macOS shows nothing in the overlay title bar; Windows shows the app name in its native title bar).

## 1. Today (`Main.dc.html`, dark, `01-Main.png`)

Purpose: everything that needs attention today, in time order.

Layout:
- Header: eyebrow date ("Friday, 11 December"), title *Today*, primary button **New reminder ⌘N**.
- **Next-up strip** (`bg-surface`, radius 10, 60 px tall):
  - Pulse Ring, idle, 32 px.
  - Title, and meta "1:00 PM · in 18 min · Spoken, then listens for 8 s".
  - Secondary button **Preview voice**.
  - Hidden when nothing is scheduled for the rest of today.
- Groups, in order: **Overdue** (`warning` label and count), **Later today**, **Completed**. Each group is a header (13/600 and count) followed by ReminderRows.
- Overdue rows carry an `Overdue` badge and the follow-up meta ("Missed at 9:30 AM · 2 follow-ups delivered").
- Completed rows: struck-through title in `text-muted`, "Done 8:04 AM · by voice", and a ghost **Undo** button, available until midnight.

States:

| State | Treatment |
|---|---|
| Loading | Skeleton rows appear only after 300 ms, so fast loads don't flash |
| Empty (all done) | "Nothing left today" plus "Next: Water the plants, tomorrow 8:00 AM" and a **New reminder** button. No illustration |
| Empty (no reminders at all) | "No reminders yet" plus a **New reminder ⌘N** button and the hint "or press ⌘K and type" |
| Error | Inline banner: "Couldn't load reminders. Scheduled reminders still arrive." plus **Retry** and the code (for example DB-LOCK) |
| Paused | Status card reads *Paused until 2:00 PM* with **Resume**. Rows stay visible, and the next-up strip says "Paused" |
| Offline | No change. Everything is local. If integrations are configured, a quiet note in Integrations says "Offline · everything works locally" |

Keyboard:
- ↑/↓ moves the row selection.
- Space completes the selected row. Undo is ⌘Z, or the toast button.
- ↵ opens the editor. ⌘⌫ deletes, with a confirm dialog for series.
- S opens the snooze menu.

## 2. Upcoming (`Upcoming.dc.html`, light, `02-Upcoming.png`)

- Header: eyebrow "9 reminders · next 30 days", title *Upcoming*, **New reminder**.
- Toolbar:
  - Search field (fills the remaining width; ⌘F focuses it).
  - **Source: All ▾** and **Repeats: Any ▾** filter menus.
- Groups: Tomorrow (with date), This week, Next week (date range), Later. Rows show the repeat rule, source label and next time, right-aligned and tabular.
- Read-only rows (from Apple Reminders) show a source label. Their menu has no Edit, just *Open in Apple Reminders*.
- Empty: "Nothing in the next 30 days" plus **New reminder**. Search with no results: "No reminders match '{q}'" plus the active filters and **Clear filters**.

## 3. All Reminders (`AllReminders.dc.html`, dark, row menu open, `11-AllReminders.png`)

The one table view; it manages series rather than occurrences.

- Header: eyebrow "14 reminders · 3 sources", title, **New reminder**.
- Toolbar: search, a segmented **Active | Paused | All**, Source and Repeats filters.
- Table: a plain `<table>` with columns *Reminder* (40%), *Next* (18%), *Repeats* (16%), *Source* (18%) and an actions column (8%).
  - Header cells are 12/500 `text-muted`.
  - Rows are 48 px with a `border-subtle` bottom border.
  - Hover uses `bg-surface`.
  - The selected row uses `bg-floating` with a 2 px inset `accent` bar on the left.
- The row menu (ContextMenu) opens from `···`, right-click, or Shift+F10 / the Menu key. It contains:
  - Edit… ↵
  - Complete today's ⌘D
  - Snooze ›
  - Skip this occurrence
  - Pause series
  - *(separator)*
  - **Delete series…** in `danger`, ⌘⌫, with a confirm dialog that names the series.
- Paused rows: title in `text-muted` and a `Paused` badge; Next shows "—".
- Responsive: the Source column hides below 960 px of window width, titles truncate with an ellipsis, and dates never wrap.

## 4. Completed (`Completed.dc.html`, light, undo toast, `13-Completed.png`)

- Header: eyebrow "Last 30 days", title. Groups: Today, Yesterday, then dates.
- Row: success check, title, meta (e.g. "Scheduled 1:00 PM · said 'I've done it' · weekdays, next Mon"), source label, completion time, and **Undo** (today only).
- Imported items read "Completed in Brahm only · still open in Apple Reminders", because there is no write-back.
- Footer note: "Completing one occurrence of a repeating reminder never removes the ones after it."
- Toast (bottom centre, `accent` background, 4 s, pauses on hover or focus): "✓ Solve five DSA questions completed · next Mon 1:00 PM" with **Undo**.

## 5. Activity (`Activity.dc.html`, dark, `14-Activity.png`)

- Header: eyebrow "Kept on this device for 30 days", title, filter chips **All · Delivered · Snoozed · Missed** (single select, `aria-pressed`).
- Day group header, then 44 px event rows:
  - Time (tabular).
  - Icon in a 22 px rounded box.
  - "**Event** · reminder", with a semantic colour on the event word only (Missed is `warning`, Completed is `success`).
  - Right-aligned detail ("By voice", "Mac was asleep · delivered on wake").
- Footer: "Activity records what happened, not what you said. Audio and transcripts are not stored."
- Empty: "No activity yet. Delivered, snoozed and missed reminders appear here."

## 6. New reminder (`CreateReminder.dc.html`, light, validation, `15-CreateReminder.png`)

A 520 px dialog over a dimmed page (scrim).
- Fields: **Title** (autofocus), **Date** and **Time** (side by side).
- Quick chips: *In 30 min · This evening 6 PM · Tomorrow 9 AM*.
- **More options**: repeat, voice, follow-ups, notes.
- Footer: "Spoken with your default voice" on the left; **Cancel** and **Create** on the right.

Validation:
- Inline and only after blur or submit.
- A past time gives a `danger` field border and the message "⚠ 11:00 AM has already passed today." with the action **Use tomorrow**.
- **Create** stays disabled until the title is non-empty and the time is valid.
- Errors are linked with `aria-describedby`.

Natural language: typing "call mom at 6" in the title may pre-fill time as a *suggestion chip* the user accepts. The design never silently rewrites fields.

Keyboard:
- ⌘↵ creates.
- Esc cancels; it confirms first if anything changed.
- Tab order: Title → Date → Time → chips → More options → Cancel → Create.

## 7. Edit reminder (`Editor.dc.html`, dark, `03-Editor.png`)

- Dialog header: "Edit reminder", a recurrence badge ("Repeats weekdays") and a close button.
- Fields: Title, Date and Time (with the time zone shown beneath, e.g. "India Standard Time"), and **Repeat** day toggles (Mon–Sun, `aria-pressed`).
- Collapsible **Voice and follow-ups**: Interaction (*Use default · Conversation ▾*), Follow up if no response (*Every 10 min, up to 3 ▾*), Spoken message (*Default*).
- **Apply time change to** (a radio group that appears only when the date or time changed on a repeating reminder):
  - *This occurrence only · Fri 11 Dec*
  - *This and future occurrences*
- Footer: **Delete…** (danger ghost) on the left; **Cancel** and **Save ↵** on the right.
- Conflict: if `expectedVersion` is stale, show the inline banner "This reminder changed. Showing the latest." Reload the fields and keep the user's unsaved edits highlighted.

## 8. Command palette (`CommandPalette.dc.html`, interactive, `06-CommandPalette.png`)

- A 640 px panel, centred at 18% from the top, opened with ⌘K / Ctrl K from anywhere in the main window.
- Input: placeholder "Search commands and reminders…" and an `esc` key hint.
- Groups:
  - **Actions:** Create reminder ⌘N, Search reminders ⌘F, Pause reminders *for 1 hour…*, Preview voice *Samantha · 1.0×*.
  - **Go to:** Open Today ⌘1, Open Upcoming ⌘2, View integrations, Open settings ⌘,.
  - **Reminders:** matching titles.
- Matching text is weighted 600. Highlighted row uses `bg-hover`.
- Footer: "↑↓ to move · ↵ to run" and a result count.
- No results: "No commands match '{q}'. Press ↵ to create a reminder named '{q}'."
- ARIA: input `role="combobox"`, `aria-expanded`, `aria-controls` pointing at a `role="listbox"`, `aria-activedescendant` on the highlighted option. Group labels use `role="group"` with `aria-label`.

## 9. Integrations (`Integrations.dc.html`, light, collapsed sidebar, `08-Integrations.png`)

- Intro: "Bring reminders you already have into Brahm. Brahm reads them; it does not change them."
- **On this Mac:** Apple Reminders. "Read-only · macOS only · selected lists", a `Permission required` badge (`warning`) and **Allow access…**. Note below: "Marking an imported reminder done in Brahm completes it here only…"
- **Not built yet:** Google Calendar, Google Tasks, Todoist, Microsoft To Do and Outlook Calendar. Each has a neutral `Not implemented` badge and no buttons.
- IntegrationRow statuses: `available`, `connected` (success dot plus "Synced 2 min ago"), `permission` (warning plus action), `denied` (text plus **Open System Settings**), `unsupported` ("Needs macOS" on Windows and Linux), `notImplemented`.

## 10. Settings (`Settings.dc.html` and `SettingsAll.dc.html`, `07-Settings.png`, `16-SettingsAll.png`)

Separate window on macOS (⌘,); on Windows and Linux a full-height page in the main window, so a separate window isn't required. Left nav 220 px:
1. General
2. Appearance
3. Voice
4. Voice interaction
5. Reminders
6. Quiet hours
7. Privacy
8. About

Rows are grouped in bordered groups (radius 10) and never shown as cards. Each SettingsRow has a label, an optional description (12 px `text-muted`) and a control on the right. Changes apply immediately; there is no Save button.

| Section | Rows |
|---|---|
| General | Open at login (with an OS-approval note) · Keep running when the window closes · On launch, show ▾ · Clock 12/24-hour · Week starts on ▾ |
| Appearance | Appearance Dark/Light/System · Density Comfortable/Compact · Reduce motion (also follows the system) · Theme thumbnails |
| Voice | Speak reminders · Voice ▾ (installed voices) · Preview ▶ · Speaking rate slider (0.5–2.0×) · Volume (System) · Discreet speech · Stay silent in meetings (disabled and *unsupported* where no signal exists) |
| Voice interaction | Mode cards: Conversation / Push-to-talk / Voice only · Listen for up to [−] 8 s [+] (range 4–15) · Stop when I stop speaking · Microphone status (Allowed / Not allowed + action) · Engine (`[ENGINE]`) · Languages · Keep transcripts (off by default) |
| Reminders | Default interaction ▾ · Default snooze ▾ · Follow up every ▾ · Stop after ▾ (then marked Missed) · Missed reminders ▾ |
| Quiet hours | Quiet hours on/off · From · Until · Days (7 toggles) · Let high-priority reminders speak · Pause everything ▾ |
| Privacy | Microphone access · Keep transcripts · Online services: None · Diagnostics: Off · **Delete all local data…** (danger, typed confirmation) |
| About | Version `[VERSION]` (build `[BUILD]`) · Platform · Speech output · Speech input `[ENGINE]` · Licenses (View) · Diagnostics Export… |

## 11. Onboarding (`Onboarding.dc.html` and `OnboardingSteps.dc.html`, `09-Onboarding.png`, `17-OnboardingSteps.png`)

A single 1120×760 window with a centred 440 px column, a step indicator ("3 of 5" with five segments), Back on the left, and **Skip setup** plus **Continue** on the right.

1. **Meet Brahm.** XL Pulse Ring, "Your reminders, finally heard.", a one-sentence explanation, **Get started**, *Skip setup*.
2. **Choose a voice.** A radio list of installed voices with a per-row ▶ Preview (Stop while playing), a speaking-rate slider and an optional "What should Brahm call you?".
3. **How will you answer Brahm?** Three mode radio cards: Talk back automatically (listens for 8 s), Push to talk, Just speak to me (no mic). Privacy note: "macOS will ask for microphone access when you continue. Brahm never listens in the background, never keeps audio, and works fully if you say no." The OS permission prompt appears only after **Continue** with a mic mode selected.
4. **Bring your reminders (optional).** Apple Reminders **Connect…** (macOS only). "Coming later" lists unbuilt providers as text, not buttons. Denied state: "Brahm can't see your Apple Reminders. Allow it in System Settings › Privacy › Reminders, or skip for now."
5. **Try it once.** A sample reminder ("Drink a glass of water") in a floating-panel preview, three numbered instructions, **Send the sample reminder** (arrives in 10 s), and *Finish without trying*. The sample is deleted afterwards.

On Windows and Linux, the step 3 and step 4 copy replaces "macOS" and "System Settings" with the platform's names. Step 4 shows Apple Reminders as *Needs macOS*.

## 12. Menu bar / tray (`MenuBar.dc.html`, `10-MenuBar.png`; Windows in `Platforms.dc.html`)

macOS dropdown (300 px, under the status item):
- Header: "● Brahm is active" and "🔈 Voice on".
- A next-up card: "Next · in 18 min", title, time.
- *Later today* (up to three) and an overdue line in `warning`.
- Actions: New reminder… ⌘N · Speak reminders ✓ · Pause reminders › (15 min, 1 hour, until tomorrow, custom) · Open Brahm ⌘O · Settings… ⌘, · Quit Brahm ⌘Q, with the note "Reminders won't be delivered while Brahm is closed."

Windows: left-click opens a flyout (status, next, **New reminder · Pause · Open**). Right-click opens the native menu with the same items. Linux: AppIndicator menu with the same items. If there's no tray, closing the window asks whether to keep Brahm running.

Icon states: `active`, `paused`, `attention` (an overdue or missed reminder is waiting), `listening` (mic live; macOS only, Windows shows it in the panel). Files are in `assets/icons/`.

## 13. Floating reminder

Fully specified in [COMPONENT-SPECIFICATIONS.md §FloatingReminder](COMPONENT-SPECIFICATIONS.md#8-floatingreminder) and [VOICE-INTERACTION-SPEC.md](VOICE-INTERACTION-SPEC.md). Boards: FloatingStates, FloatingMore, Conversation, ConvPanel.

## 14. Interface states (`ComponentStates.dc.html`, `21-ComponentStates.png`)

The authority for default, hover, pressed, focused, selected, disabled and loading on buttons, rows, fields and controls, and for the screen-level states loading, empty, error, success, permission denied, unsupported and offline. Copy rules for those states:
- Say what happened, then what still works ("Scheduled reminders still arrive"), then one action.
- Never blame the user.
- Never show a raw error. Show a short code the user can quote.
