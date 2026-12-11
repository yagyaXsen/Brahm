# Platform validation matrix

macOS and Windows are the primary product targets. Validate on the owner’s Mac first, then a supported Windows 11 device. Linux is secondary. Record OS, architecture, WebView/runtime version, session type and build hash for each observation.

| Capability | macOS | Windows | Linux |
|---|---|---|---|
| Build | PASS · macOS 27.2.1 arm64 local locked build and prior macos-15 CI. macOS 14 device pending. | PASS · windows-2025 CI, unbundled debug. Windows 11 device pending. | PASS · ubuntu-24.04 CI and Debian 13 x86_64 Cloud, unbundled debug. |
| Desktop startup / IPC | PASS · Native process and SQLite initialization. BLOCKED · Visible window and IPC automation denied. | NOT TESTED | BLOCKED · Xvfb startup stopped before IPC because the WebKitGTK helper was unavailable at its system path |
| Speech | MANUAL VALIDATION REQUIRED · System speech adapter compiled. Confirm audible sample, scheduled speech, cancellation and output routing. | MANUAL VALIDATION REQUIRED · Native adapter pending | NOT TESTED · No supported speech service in this Cloud session. Mock only. |
| Tray / reopen | MANUAL VALIDATION REQUIRED · Menu bar | MANUAL VALIDATION REQUIRED · Notification area | MANUAL VALIDATION REQUIRED · Host and compositor dependent |
| Main window closure | MANUAL VALIDATION REQUIRED · Close hides with a tray; fallback minimizes | MANUAL VALIDATION REQUIRED · Taskbar and notification-area behavior | MANUAL VALIDATION REQUIRED · Keep a usable path without a tray host |
| Floating reminder | MANUAL VALIDATION REQUIRED · Focus, Spaces, fullscreen | MANUAL VALIDATION REQUIRED · Focus, multiple displays | MANUAL VALIDATION REQUIRED · Wayland and X11 restrictions |
| Scheduling | PASS · Six local core tests. MANUAL VALIDATION REQUIRED · Background and tray controls. | NOT TESTED on device | PASS · Core deterministic tests. Desktop runtime pending. |
| Persistence | PASS · App-data migration and integrity check. MANUAL VALIDATION REQUIRED · Create and restart through the UI. | NOT TESTED on device | PASS · SQLite disk reopen test. App-data path pending. |
| Resume recovery | MANUAL VALIDATION REQUIRED · Physical sleep | MANUAL VALIDATION REQUIRED · Physical sleep | PASS · Simulated clock reconciliation. Physical sleep pending. |
| Autostart | NOT TESTED · Evaluate SMAppService/plugin | NOT TESTED · Evaluate user startup/plugin | NOT TESTED · Evaluate XDG autostart/plugin |
| Accessibility | MANUAL VALIDATION REQUIRED · VoiceOver and keyboard | MANUAL VALIDATION REQUIRED · Narrator and keyboard | MANUAL VALIDATION REQUIRED · Orca and keyboard |
| Packaging / signing | NOT TESTED | NOT TESTED | NOT TESTED |
| External integrations · post-MVP | DEFERRED · Historical EventKit research | DEFERRED | DEFERRED |

[Recorded GitHub Actions run](https://github.com/yagyaXsen/Brahm/actions/runs/48768052322) verified the compile and link stage on all three OS runners.

The Milestone B CI run for `73b3603` passed shared checks and all three native builds. [GitHub Actions](https://github.com/yagyaXsen/Brahm/actions/runs/48873275993)

## Device checklist

1. Build from the [locked sources](../spikes/tauri-feasibility/README.md). Run the desktop executable and verify the first snapshot, structured validation errors and successful scheduling. Inspect the app-data location without opening real reminder data.
2. Schedule a sample, close the main window before delivery and restore it. Repeat with tray Hide and Open when the tray is accessible. Quit and confirm the process stops. Verify the main UI supplies a Quit action without a tray.
3. Check the panel while another application has focus, with secondary displays, in fullscreen and across workspaces where supported. Confirm Done and Snooze update the matching revision. Dismiss must preserve the reminder. Repeated reconciliation must not create stacked panels or duplicate the same claim.
4. Schedule a test, quit, reopen after the deadline, and reconcile twice. Repeat through physical sleep and while the screen is locked. Record time to reconcile after waking and whether the system tried to present while locked. The spike uses a timer fallback, not a native wake hook.
5. Navigate by keyboard only, focus the panel explicitly, and read controls and error messages with the platform screen reader. Check light/dark rendering and resizing.
6. On macOS, use Speak sample and Stop speech. Test an installed voice offline, cancellation, queue ordering, missing voices and audible playback in each desired language. A mock or callback alone is insufficient.
7. Once an opt-in autostart adapter exists, enable explicitly, verify OS status, log out and back in, then disable and retest. Test packaging/signing and OS permissions separately from the debug executable.
8. For future integrations research on macOS, use the [Swift research checklist](18-manual-validation-checklist.md) with a disposable Apple Reminders list for EventKit permission and identity behavior. Keep source records unchanged from Brahm.

Approve Phase 2 after a real Mac run and a credible Windows device validation path. Resolve build or IPC issues and document accepted fallbacks for unresolved native behavior. Validate Linux coverage before making Linux support claims.

## Owner device evidence · macOS Phase 1B

| Check | Status |
|---|---|
| Application startup | PASS · Owner reported |
| Audible voice playback | PASS · Owner reported |
| Stop speech | PASS · Owner reported |
| Scheduled reminder | PASS · Owner reported |
| Background execution | PASS · Owner reported |
| Floating reminder | PASS · Owner reported |
| Menu bar | PASS · Owner reported |
| Snooze | PASS · Owner reported |
| Completion | PASS · Owner reported |
| Pause and resume | PASS · Owner reported |
| Restart recovery | PASS · Owner reported |
| Physical sleep and wake | PASS · Owner reported |

This evidence covers the Phase 1B build. Microphone recognition, detailed
focus and accessibility checks, and Windows and Linux device operation
remain open.

| Two-way voice check | macOS | Windows | Linux |
|---|---|---|---|
| On-device recognition capability | PASS · en-US capability flag on the owner Mac. Hindi offline asset unavailable. | NOT TESTED | NOT TESTED |
| Audio capture and transcription | MANUAL VALIDATION REQUIRED · Both push-to-talk and opt-in conversation | NOT TESTED · Button fallback | NOT TESTED · Button fallback |
| Voice intent and persistence | PASS · Deterministic Rust/SQLite and simulated callback tests. MANUAL VALIDATION REQUIRED · Actual spoken snooze. | Shared automated logic | Shared automated logic |

## Owner-reported core voice result

macOS · PASS, owner-reported for the core two-way interaction in the spike.
The separate microphone cases and the production app's complete voice
workflow still require device checks.
