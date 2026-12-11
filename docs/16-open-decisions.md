# Open decisions

## Phase 1 working approvals

Brahm targets native macOS 14 Sonoma with SwiftUI, AppKit as needed, SwiftData and native speech. Use a local development build. Apple Reminders access is read-only, with completion write-back deferred. Native recurrence covers daily, weekly and selected weekdays. Onboarding defaults to Persistent, snooze defaults to 10 minutes, and the three automatic follow-ups are due at 5, 15 and 30 minutes after initial delivery, subject to delivery policy. Retain activity for 90 days with future configurability. Account creation, cloud storage, backend services, paid AI and continuous microphone monitoring are outside scope. Natural-language and push-to-talk features are deferred.

## Still open

| Decision | Recommendation | Evidence needed |
|---|---|---|
| External recurrence and identity | Schedule only confidently timed records with stable identity. Keep imported records inactive when ambiguous. | EventKit tests across timed and date-only items, edits, source completion, recurring rollovers and real restarts. |
| Recovery policy | Evaluate 30-minute initial grace, one catch-up speech per backlog and the proposed two-hour retry expiry. | Sleep, lock, restart, simultaneous deadlines and interruption observations. |
| Recurrence zone | Preserve series zone across travel. | Production decision on floating zone and DST edge cases. |
| Hardware and distribution | Validate Apple Silicon first. Evaluate Intel and any public distribution separately. | Signed build, entitlements and login registration on the intended target. |
| P1 network speech | Prefer on-device recognition with explicit consent for any future network processing. | Locale/device support plus owner decision. |

## Feasibility and assumptions

The selected Cloud machine has no Swift compiler, Apple build tools or macOS SDK. See the [feasibility report](17-macos-feasibility-report.md) for current verification status. Requests to Apple Developer documentation returned HTTP 403 at the proxy. The API references below are verification targets. Proposed macOS behavior and numerical targets remain unverified.

| Check | Verify in M0 or assigned later milestone | Fallback |
|---|---|---|
| EventKit authorization and changes | macOS 14 full reminder access, usage strings, sandbox entitlement, permission revocation timing, notification availability, timed/all-day date components, recurring completion and ID stability | Read-only timed subset, explicit unsupported state, manual refresh |
| SwiftData | Atomic occurrence/attempt changes, uniqueness, reopen and migration at app load | Evaluate SQLite if reliability evidence warrants it |
| Window and wake | Wake and calendar-change signals, menu operation with closed window, nonactivating multi-display/Spaces and fullscreen behavior | Menu bar and optional system notification, foreground recovery |
| Login | SMAppService registration, user approval state and behavior in signed builds | Show status and run when opened manually |
| Audio and locale | Installed voice availability offline, cancellation, overlapping audio, Hindi and Hinglish quality | Visual delivery and available local voice selection |
| Speech input | P1 on-device flag by device/locale, permission strings and interaction with playback | Text/buttons, no claim of universal offline transcription |
| Context signals | P1 explicitly configured busy hours first. Validate any Focus or presentation signal before using it. | Quiet hours, pause and explicit user schedule |
| System notifications | Delivery during termination, privacy settings, identifier cancellation and stale notification action handling | Keep in-app delivery and bounded catch-up authoritative |

Apple reference targets · [EventKit](https://developer.apple.com/documentation/eventkit), [SwiftData](https://developer.apple.com/documentation/swiftdata), [MenuBarExtra](https://developer.apple.com/documentation/swiftui/menubarextra), [NSWorkspace](https://developer.apple.com/documentation/appkit/nsworkspace), [SMAppService](https://developer.apple.com/documentation/servicemanagement/smappservice), [UserNotifications](https://developer.apple.com/documentation/usernotifications), [Speech](https://developer.apple.com/documentation/speech), [AVSpeechSynthesizer](https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer).
