# Implementation plan

Phase 1 authorizes M0 only. Begin subsequent implementation milestones after explicit owner approval. Run device-dependent milestones on a Mac with the supported Xcode SDK and a test account. Each milestone has an independent exit check.

| Milestone | Depends on | Deliverable and exit check |
|---|---|---|
| M0 Platform feasibility | Approval | Signed macOS 14 spike for EventKit access, timed recurring source identity, wake, window close, audio and login approval. Record reproducible findings and agree on fallbacks. |
| M1 Domain and persistence | M0 decisions | Definitions, slots, revisions, migration and repository tests. Verify restart, DST and recurrence isolation with fixture stores. |
| M2 Engine | M1 | Single deadline timer, claims, quiet hours, snooze, skip, complete, bounded retries, fault recovery. Simulated-clock tests pass without sleeps. |
| M3 Native management | M1 | SwiftUI navigation, editor, search, filters, Today/Upcoming and history. UI tests cover a full create/edit/complete path. |
| M4 Voice, panel and lifecycle | M2, M3 | Native speech, menu bar, presenter, onboard and preferences. Device check verifies window closure, keyboard, quiet hours and no-audio recovery. |
| M5 Apple projection | M0, M2, M3 | Read-only EventKit adapter, list controls, reconciliation and disconnect. Verify refresh deduplication, external completion, revocation and unsupported items. |
| M6 P0 acceptance | M4, M5 | Run fault, performance and accessibility scenarios on supported Macs. Document measured gaps and close release-blocking reliability issues. |
| P1 follow-on | P0 acceptance and scope approval | First typed commands, then push-to-talk, shortcuts and limited context. Validate each against existing command and privacy boundaries. |

M0 should use disposable lists and a small feasibility target. Its output is a decision record plus observed OS behavior. Keep the production implementation gated on the findings.
