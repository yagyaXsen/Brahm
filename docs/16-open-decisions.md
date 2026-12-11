# Open decisions

## Direction

Use Tauri v2, React, TypeScript, shared Rust and SQLite. Target macOS and Windows first with Linux secondary. The Swift spike remains historical research. External integrations follow standalone validation. Preserve read-only EventKit as a future candidate. Keep accounts, backend infrastructure, cloud storage, always-on microphone and paid AI outside the core.

## Owner and device validation decisions

| Decision | Recommendation | Evidence |
|---|---|---|
| Product baseline | macOS 14+ arm64, Windows 11 x64 and Linux candidates Ubuntu 24.04/Debian 13 x86_64. Evaluate other architectures later. | Builds, device tests, WebView and packaging compatibility by OS. |
| Default reminder behavior | Persistent, ten-minute snooze, 5/15/30-minute follow-ups with three maximum, 30-minute catch-up, 90-day activity retention. | Owner review and interruption/recovery trials. |
| Native speech | Common contract and in-process platform adapter where practical. | Audible playback, cancellation, languages and permission checks on each OS. |
| Overlay and tray | Retain a usable main-window fallback if either is restricted. | Test fullscreen, sessions, displays, Wayland/X11 and keyboard access. |
| Apple identity and timing · post-MVP | Suppress delivery for ambiguous imports. Keep completion write-back deferred. | Timed/all-day/recurring EventKit records and stable source IDs. |
| Launch at login | Evaluate platform-native or narrowly scoped Tauri integration, explicit opt-in only. | Actual registration, disable, logout/login and accessible status. |
| Distribution | Start with local development. Decide signing and supported packages after native validation. | Verify signing, credentials/permissions and packaging on each OS. |

See the [platform validation matrix](18-platform-validation-matrix.md) for observed results and gaps.
