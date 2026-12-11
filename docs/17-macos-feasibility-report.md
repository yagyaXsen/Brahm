# macOS feasibility report

**Milestone status · Partially complete. Phase 2 remains gated.** The isolated spike, automated test sources, and manual protocol are in the repository. Build and execution evidence require a Mac.

## Environment and build evidence

| Check | Observation | Status |
|---|---|---|
| OS and CPU | `uname -sm` reports Linux x86_64. macOS version is unavailable. | PASS · Environment identified |
| Xcode, Swift, command-line tools and active developer directory | `command -v` found none of `xcodebuild`, `swift`, `xcode-select`, `xcrun` or `sw_vers`. No active Apple SDK can be queried. | BLOCKED |
| Signing | `codesign` and `security` unavailable. Project declares local signing, a stable development ID and sandbox capability. Signing identity, effective entitlements and TCC behavior remain unverified. | BLOCKED |
| Repository | Existing planning documents preserved and edited selectively for approved decisions. Spike is independent under `spikes/BrahmFeasibility`. | PASS · Workspace inspection |
| Build and test | The native build and four XCTest cases could not be executed. See [exact Mac commands](18-manual-validation-checklist.md). | BLOCKED |
| Static integrity | Project/scheme references, XML plists and documentation links checked in Cloud. | PASS · Static verification only |

## Native capabilities

| Probe | Implementation and verification status |
|---|---|
| A · Speech | AVSpeechSynthesizer with voice/rate/volume controls, queue and status callbacks. Audibility, cancellation, offline voices and window-close behavior require manual validation. |
| B · Menu bar | MenuBarExtra, independent session lifetime, pause/resume, window reopen and Quit. MANUAL VALIDATION REQUIRED. |
| C · Panel | Single AppKit nonactivating floating panel with Done, Snooze and Dismiss, plus explicit menu focus. Spaces, fullscreen, displays, VoiceOver and passive focus require manual validation. |
| D · Scheduling | Persisted deadlines, one rearmed task timer and stable claim keys. Dedupe and deadline tests BLOCKED. Timing and responsiveness require manual validation. |
| E · Recovery | Reconcile on startup, wake, clock change and session return. Group recovery by limiting speech to one reminder per pass and showing remaining items in the diagnostic list. Sleep, restart, lock and clock behavior require manual validation. |
| F · SwiftData | Separate experimental store, explicit claim save before effects, update/complete/delete and fail-closed error state. Reconciliation tests BLOCKED. On-disk relaunch and failed initialization require manual validation. |
| G · Apple Reminders | Read-only full-access request, list-scoped fetch, in-memory snapshot, refresh, change invalidation, timing/recurrence fields and duplicate counters. Source identity, date precision and permission lifecycle require manual validation. No fetched item is scheduled. |
| H · Login | SMAppService registration starts only through explicit Enable, with status and Disable controls. Signing, approval, app location and real logout/login require manual validation. |
| I · Follow-ups | Experimental 10/20/30-second offsets, at most three slots, ten-minute snooze and stale-action guards. Logic tests BLOCKED. Playback and interruption behavior require manual validation. |

## Risks and recommendations

In-process playback is unavailable while the Mac sleeps, is powered off or the app is terminated. The spike defers when public workspace-session notifications indicate inactivity. Whether those notifications cover ordinary screen lock and how audio or windows behave there remains a Mac test. Catch-up defaults to 30 minutes and older initial or snoozed deadlines show as overdue. Claims are committed before requesting playback, so an abrupt termination can leave an uncertain attempt that is retained without replay. This reduces duplicates at the cost of a possibly unheard reminder.

The panel uses supported window levels and collection behaviors. Keep menu bar access as the fallback for fullscreen or other presentation restrictions. Select an actual installed voice and listen when testing offline playback. Callbacks record playback state, not audibility. The spike tests serialized output and bounded recovery rather than production recurrence, quiet hours or a production backlog interface.

Keep provider data read-only and separate from scheduling. EventKit access, signed sandbox behavior, date precision, external-ID stability and recurring rollover are the highest-risk release assumptions. If tests cannot establish a trustworthy timed occurrence key, keep those records visible without scheduling. Snapshot titles and identifiers are displayed for the selected owner-created test list and stay out of diagnostic events and committed fixtures.

Apple’s documentation host returned a proxy 403 in this Cloud environment. References are supplied for Mac-side verification. [EventKit](https://developer.apple.com/documentation/eventkit), [AVSpeechSynthesizer](https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer), [MenuBarExtra](https://developer.apple.com/documentation/swiftui/menubarextra), [NSPanel](https://developer.apple.com/documentation/appkit/nspanel), [NSWorkspace](https://developer.apple.com/documentation/appkit/nsworkspace), [SwiftData](https://developer.apple.com/documentation/swiftdata), [SMAppService](https://developer.apple.com/documentation/servicemanagement/smappservice).
