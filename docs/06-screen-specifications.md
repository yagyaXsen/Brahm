# Screen specifications

Wireframes read top to bottom. Use native toolbar, sidebar, list and sheet semantics. Each screen exposes a heading and sensible Tab order. Return activates an enabled default action in forms. Escape cancels sheets and hides an explicitly focused reminder panel. Loading appears only while data is pending, with cached content retained where possible.

| Screen | Textual wireframe and actions | States and keyboard |
|---|---|---|
| Onboarding | Step heading → Intro → Voice preview → Voice interaction → Preferences → Run test → Finish | Back retains selections. Denied access keeps Skip available. Test uses a disposable sample with Done and Snooze. Resume after interruption. |
| Today | Date + New → Overdue → Upcoming today → Completed today | Empty offers New Reminder. Loading preserves sidebar. Storage error offers Retry. Arrow keys select rows, Return opens detail. |
| Upcoming | Heading → Tomorrow → This week → Later | Empty links to New. Loading and errors follow Today. Show time/zone and local-snooze label where relevant. |
| All Reminders | Heading + New → Search and status/list filters → Grouped definition rows | Empty differs from no search matches, which offers Clear filters. Command-F focuses search. |
| Completed | Heading → Date sections → Completion rows → Detail | Empty explains where completed items appear. Row actions use keyboard menus. Immediate Undo appears only for a valid local completion. |
| Editor | Title → Date / Time / Zone → Details disclosure → Cancel / Save | Seed reasonable editable time. Show field errors in place, focus first invalid field and retain values after save failure. Offer This occurrence / Future series on applicable edits. |
| Integrations · future | Apple Reminders → Permission/status → Selected lists → Last success → Refresh / Disconnect | Show initial loading, no lists, denied, revoked and refresh failure. List toggles have descriptive labels. Disconnect confirms local consequences. |
| Activity | Filter → Timestamp / event / source rows → Detail | Empty says no delivery or action has been recorded. Show storage error with Retry. Ensure rows announce dates and status. |
| Settings | General, Voice, Reminders, Quiet Hours, Privacy | Preview is cancellable. Explain unavailable voices and login-registration approval. Show local data deletion confirmation. Voice modes are output only, push-to-talk and opt-in conversation. |
| Tray or menu bar | Active/paused + speech state → Next items / overdue count → New / Open / Settings / Pause or Resume / Quit | Empty shows no upcoming items. Show storage or permission error as relevant. Standard menu navigation. Quit explains delivery stops if appropriate. |
| Floating panel | Title → Notes (bounded) → Time / source → Speaking status → Done / Snooze / More / Close | More contains Acknowledge, Reschedule and applicable Skip. Provide Start and voice response with keyboard and button equivalents. On stale action show current state or close when resolved. Present on active screen when supported, otherwise provide menu bar and optional notification fallback. |

Use platform conventions for shortcuts, such as Command-N on macOS and Control-N on Windows and Linux. Retain a main-window route when tray or overlay support is unavailable. Use an explicit menu action to activate the panel for keyboard focus. Avoid stacking panels across displays.

## Approved production handoff

Use the [approved screen specifications](../design/SCREEN-SPECIFICATIONS.md)
and [reference renders](../design/references/screenshots/README.md) for
Today, Upcoming, All Reminders, Completed, Activity, New and
Edit, Command Palette, Settings, the five onboarding steps, the tray, the
floating reminder and expanded conversation. Preserve the approved Integrations references for future work. Hide Integrations in standalone navigation or present a clearly labelled coming-later page with no connection actions.

The [platform spec](../design/PLATFORM-SPEC.md) defines a 1120 × 760 default,
800 × 600 minimum, 60 px sidebar below 960 px and a 1040 px main content cap
with narrower Settings and Integrations. Implement the responsive sidebar
collapse and platform conventions in the application. The prototype uses
fixed sidebar variants.
