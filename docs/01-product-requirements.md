# Product requirements

Visual alerts are easy to miss while studying or working. A student repeating a daily coding session needs a reminder she can defer without changing the series. A developer presenting needs control over interruptions.

## Goals and acceptance

| Requirement | User outcome | Acceptance |
|---|---|---|
| R1 Local reminders | Create, find and manage commitments | Save a timed reminder offline, then find it using search and filters after relaunch |
| R2 Recurrence | Manage today's commitment independently | Complete or skip today's occurrence and still see the next date |
| R3 Delivery | Hear or read a reminder | With the app running, a due reminder presents actions even with speech disabled |
| R4 Interruption control | Defer or silence reminders predictably | Snooze, pause, quiet hours and bounded retries follow the [engine rules](09-reminder-engine.md) |
| R5 Lifecycle | Keep reminders active across window closure | Close the window, receive a due reminder, then verify bounded recovery after sleep |
| R6 Standalone operation | Use Brahm offline with local data | Complete onboarding, create, edit and delete reminders, and verify persisted two-way snooze with an installed offline recognizer, networking disabled and no external account |
| R7 Understand outcomes | See what happened | Activity distinguishes presentation, snooze, completion, skip and missed delivery |
| R8 Accessible controls | Use the full core workflow without speaking | Create, reach and act on a reminder by keyboard and VoiceOver |
| R9 Two-way voice | Reply to the current reminder offline where supported | Speak a bounded snooze request, save it against the current revision, and hear confirmation after persistence. Offer the same action by keyboard. |

## Scope and status

**P0 requirements** include the above, basic daily/weekly/selected-weekday recurrence, Gentle and Persistent modes, local voice preferences and launch-at-login preference. The primary targets are macOS and Windows. Linux is secondary, with Android and iOS deferred. Start device validation on macOS. Platform baselines are proposals until validated.

**P1 candidates** include monthly/custom recurrence, general-purpose typed natural language, explicit task shortcuts, and Smart Mode limited to supported context. **After standalone validation**, evaluate Apple Reminders, Google Calendar, Google Tasks, Todoist, Microsoft To Do and Outlook Calendar. Advanced AI, cloud voices, cross-device sync and broader platforms are later decisions. Team features, continuous listening, remote storage and autonomous execution are outside the initial product.

Engineering targets and verification are in [testing and acceptance](14-testing-and-acceptance.md). Product choices awaiting approval are in [open decisions](16-open-decisions.md).
