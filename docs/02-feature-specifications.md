# Feature specifications

## P0

| Feature | Behavior |
|---|---|
| Native management | Require a nonblank title and valid future date/time. Optional notes, priority and list/category. Search title and notes locally. Filter by source, list and status. Delete a series with confirmation and cancel its pending items. Offer immediate Undo after local completion when the same occurrence is still eligible and its revision is unchanged. Undo returns it to acknowledged, with no automatic speech. |
| Basic recurrence | Daily, weekly and selected weekdays. Series edits apply to future slots and show the scope before saving. An occurrence reschedule preserves its identity and the series rule. Skip is occurrence-only. Monthly/custom rules move to P1. |
| Speech and panel | Local template and system voice, selectable voice/language/rate/volume/tone, optional name and preview. Show scheduled time, source, description, playback status and action controls. Close hides the panel. Acknowledge explicitly to stop retries under the default policy. |
| Snooze and reschedule | A default of 10 minutes, with presets of 5, 10, 15, 30 and 60 minutes plus a positive custom duration. Reschedule offers later today, tomorrow or a future date/time. Show effective time and zone before confirmation. Imported snooze is device-only. |
| Modes and follow-ups | Persistent is the onboarding default, with automatic follow-ups at 5, 15 and 30 minutes after initial delivery. Gentle defaults to one delivery. Global policy and optional per-reminder override bound count, duration and speech. Explicit show-again actions count as user-created deliveries. See [engine rules](09-reminder-engine.md). |
| Quiet hours and pause | Support selected days, overnight ranges, timed or indefinite pause and explicit high-priority quiet-hours exceptions. Pause always wins. Show next resume time when known. |
| Lifecycle and recovery | Tray or menu bar remains usable where supported when the main window closes. Explicit Quit ends in-process delivery. Opt in to system login registration. Reconcile on launch/wake and report missed occurrences. |
| Apple Reminders | On macOS, connect in context, select lists, toggle spoken delivery per list, refresh, show errors and disconnect. Completion is explicitly local unless performed in Apple Reminders. See [operation policy](10-integrations.md). |
| Activity | Show a chronological action log by reminder, with a proposed 90-day retention window. Record visual presentation and speech outcome separately. Include no analytics or scores. |
| Accessibility | Semantic controls, platform screen-reader labels, keyboard navigation and text actions for every spoken prompt. Nonactivating delivery has a menu bar route to open the panel for keyboard use. |

## Later features

P1 adds editable natural-language drafts, push-to-talk with permission and text fallback, URL/app/file shortcuts requiring explicit Start, scoped Apple write-back evaluation, and Smart Mode using explicit schedules before any OS context signal. P2 considers the providers and capabilities in [integrations](10-integrations.md).
