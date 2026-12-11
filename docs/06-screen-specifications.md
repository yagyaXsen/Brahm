# Screen specifications

Wireframes read top to bottom. Use native toolbar, sidebar, list and sheet semantics. Each screen exposes a heading and sensible Tab order. Return activates an enabled default action in forms. Escape cancels sheets and hides an explicitly focused reminder panel. Loading appears only while data is pending, with cached content retained where possible.

| Screen | Textual wireframe and actions | States and keyboard |
|---|---|---|
| Onboarding | Step heading → Intro → Voice/Preview → Connect/Skip → Preferences → Run test → Finish | Back retains selections. Denied access keeps Skip available. Test uses a disposable sample with Done and Snooze. Resume after interruption. |
| Today | Date + New → Overdue → Upcoming today → Completed today | Empty offers New Reminder. Loading preserves sidebar. Storage error offers Retry. Arrow keys select rows, Return opens detail. |
| Upcoming | Heading → Tomorrow → This week → Later | Empty links to New. Loading and errors follow Today. Show time/zone and local-snooze label where relevant. |
| All Reminders | Heading + New → Search and source/status/list filters → Grouped definition rows | Empty differs from no search matches, which offers Clear filters. Command-F focuses search. Unavailable integration data is identified. |
| Completed | Heading → Date sections → Completion rows → Detail | Empty explains where completed items appear. Row actions use keyboard menus. Immediate Undo appears only for a valid local completion. |
| Editor | Title → Date / Time / Zone → Details disclosure → Cancel / Save | Seed reasonable editable time. Show field errors in place, focus first invalid field and retain values after save failure. Offer This occurrence / Future series on applicable edits. Imported detail exposes local controls and source guidance. |
| Integrations | Apple Reminders → Permission/status → Selected lists → Last success → Refresh / Disconnect | Show initial loading, no lists, denied, revoked and refresh failure. List toggles have descriptive labels. Disconnect confirms local consequences. |
| Activity | Filter → Timestamp / event / source rows → Detail | Empty says no delivery or action has been recorded. Show storage error with Retry. Ensure rows announce dates and status. |
| Settings | General, Voice, Reminders, Quiet Hours, Privacy | Preview is cancellable. Explain unavailable voices and login-registration approval. Show local data deletion confirmation. AI controls appear with P1. |
| Tray or menu bar | Active/paused + speech state → Next items / overdue count → New / Open / Settings / Pause or Resume / Quit | Empty shows no upcoming items. Show storage or permission error as relevant. Standard menu navigation. Quit explains delivery stops if appropriate. |
| Floating panel | Title → Notes (bounded) → Time / source → Speaking status → Done / Snooze / More / Close | More contains Acknowledge, Reschedule and applicable Skip. Add Start and voice response in P1. On stale action show current state or close when resolved. Present on active screen when supported, otherwise provide menu bar and optional notification fallback. |

Use platform conventions for shortcuts, such as Command-N on macOS and Control-N on Windows and Linux. Retain a main-window route when tray or overlay support is unavailable. Use an explicit menu action to activate the panel for keyboard focus. Avoid stacking panels across displays.
