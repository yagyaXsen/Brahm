# Production desktop foundation

Brahm now lives at the root of the repository. The React app uses the
approved token sheet directly and bundles Geist and Geist Mono from
`geist@1.10.0` with the SIL Open Font License. The tray uses raster exports
of the approved marks. The app icons derive from the handoff concepts.
The two feasibility projects retain their original bundle IDs and data.

The main window provides Today, Upcoming, All Reminders, Completed,
Activity, Settings and five local onboarding steps. The reminder editor,
keyboard command palette and floating reminder use the same tokens. The
layout defaults to 1120 × 760 with an 800 × 600 minimum and a 60 px sidebar
below 960 px. The standalone app omits integrations from navigation.

The reminder crate uses a versioned SQLite schema and independent
revision-checked transactions for edits and actions. Due attempts are
persisted before output. A 60-second reconciliation ceiling covers
clock changes and resume when no native power event arrives. The first
valid claim in a batch is presented in the floating window. Additional
due items remain actionable in the main list. Physical output can be
lost if the app exits after claiming an attempt and before presentation.

On macOS, the shell uses native system speech and bounded on-device
English recognition via Apple Speech and AVAudioEngine. The application
never captures continuously or retains audio/transcripts. Low-confidence
actions require a visual review. Windows and Linux use visual actions
until native speech adapters are verified. All OSes use a native tray menu
where available and a visible taskbar or Dock fallback otherwise.

## Local verification

- Passed TypeScript and Vite, the locked macOS debug bundle build, strict
  ad-hoc signature verification, native process launch, and the production
  database schema version 1 and integrity check.
- Passed seven Rust tests for revision checks, recurrence, DST policy,
  retries, duplicate claims, restart recovery, and the parser.
- Rendered Today in dark at 1120 × 760 and Upcoming in light at 800 × 600
  with synthetic IPC fixtures. Compared layout to the approved boards,
  verified a 60 px sidebar and exercised creation, navigation, the keyboard
  palette, appearance, Completed and Activity. These fixtures simulate
  IPC. Desktop automation denied access to the native app window.

## Remaining acceptance work

- Verify the production Mac's complete microphone-to-persisted-snooze
  path, automatic reply, permissions, timeout, speech cancellation, tray
  and physical sleep/wake. The prior owner result applies to the spike.
- Verify Windows and Linux builds in the production workflow, then test
  platform tray and overlay behavior on devices.
- Current recurrence uses the device time zone. Persist a named IANA
  zone per series before claiming travel-safe recurrence.
- Validate active-display placement and nonactivating behavior, OS lock
  suppression, screen readers, native settings presentation and launch
  at login. The current release uses primary-monitor placement and an
  in-app Settings view. Login registration has no active control.
- Validate screenshot fidelity across the remaining reference boards,
  WebView engines and zoom levels. Test sustained resource use and
  release signing/package installation.
