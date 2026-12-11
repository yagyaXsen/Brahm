# Product requirements

Visual alerts are easy to miss while studying or working. A student repeating a daily coding session needs a reminder she can defer without changing the series. A developer presenting needs control over interruptions. A freelancer already using Apple Reminders needs to keep existing lists and choose which ones speak.

## Goals and acceptance

| Requirement | User outcome | Acceptance |
|---|---|---|
| R1 Local reminders | Create, find and manage commitments | Save a timed reminder offline, then find it using search and filters after relaunch |
| R2 Recurrence | Manage today's commitment independently | Complete or skip today's occurrence and still see the next date |
| R3 Delivery | Hear or read a reminder | With the app running, a due reminder presents actions even with speech disabled |
| R4 Interruption control | Defer or silence reminders predictably | Snooze, pause, quiet hours and bounded retries follow the [engine rules](09-reminder-engine.md) |
| R5 Lifecycle | Keep reminders active across window closure | Close the window, receive a due reminder, then verify bounded recovery after sleep |
| R6 Existing lists | Add spoken delivery without migrating | Opt in to a list, refresh twice, and get one local delivery per supported occurrence |
| R7 Understand outcomes | See what happened | Activity distinguishes presentation, snooze, completion, skip and missed delivery |
| R9 Two-way voice | Reply to the current reminder offline where supported | Speak a bounded snooze request, save it against the current revision, and hear confirmation after persistence. Offer the same action by keyboard. |
| R8 Accessible controls | Use the full core workflow without speaking | Create, reach and act on a reminder by keyboard and VoiceOver |

## Scope and status

**P0 requirements** include the above, basic daily/weekly/selected-weekday recurrence, Gentle and Persistent modes, local settings, launch-at-login preference and optional Apple Reminders access. The primary targets are macOS and Windows. Linux is secondary, with Android and iOS deferred. Start device validation on macOS. Apple Reminders is optional and macOS-specific. Platform baselines are proposals until validated.

**P1 candidates** include monthly/custom recurrence, general-purpose typed natural language, explicit task shortcuts, richer integration controls and Smart Mode limited to supported context. **P2 candidates** include additional providers, cloud voices, cross-device sync and broader platforms. Team features, continuous listening, remote storage and autonomous execution are outside the initial product.

Engineering targets and verification are in [testing and acceptance](14-testing-and-acceptance.md). Product choices awaiting approval are in [open decisions](16-open-decisions.md).
