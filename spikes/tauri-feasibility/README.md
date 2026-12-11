# Brahm Tauri feasibility spike

This experimental application shares a React/TypeScript diagnostic UI and a Rust core. SQLite uses an isolated app-data file named `tauri-feasibility.sqlite`. Use synthetic titles. The Swift project in the sibling directory remains macOS research.

## Build and run on a Mac

Use a Mac with macOS 14 or newer, Apple Command Line Tools or Xcode, Node 24 and Rust. Install Apple developer tools with `xcode-select --install` if needed. Verify `xcode-select -p`, `clang --version`, `node --version` and `rustc --version`.

From the repository root:

```sh
cd spikes/tauri-feasibility
rustup toolchain install 1.100.1 --profile minimal --component rustfmt
rustup override set 1.100.1
npm ci
npm run build
cargo test --locked -p brahm-feasibility-core
npm run tauri -- build --debug --no-bundle -- --locked
./target/debug/brahm-tauri-feasibility
```

On Windows use supported MSVC C++ build tools and WebView2. The executable ends in `.exe`. On Debian/Ubuntu install the official Tauri build prerequisites including WebKitGTK 4.1, AppIndicator and xdo development libraries. The [platform matrix](../../docs/18-platform-validation-matrix.md) describes each device check. Build automation is configured for independent OS runners. The build command produces an unbundled binary, so packaging and signing remain separate.

The frontend also builds independently with `npm run build`. A browser outside Tauri displays an explanation and cannot access the local SQLite store. Scope and configuration are described in the [feasibility report](../../docs/17-cross-platform-feasibility.md).

## macOS Phase 1B device checks

Use synthetic reminders. On macOS, **Speak sample** starts system speech through
`/usr/bin/say` and **Stop speech** cancels it. The last process status appears
under Speech. Listen to confirm the output and cancellation. The process status
alone cannot confirm that the audio reached your speakers.

1. Schedule the default DSA sample for 30 seconds. Close the main window and
   switch to another app. Confirm the menu-bar icon remains visible, the floating
   panel appears, speech is audible and typing still goes to the other app.
2. Dismiss the panel. From the tray, open diagnostics and verify the item is
   still awaiting action. Use **Focus reminder panel**, then Tab and Return to
   choose **Snooze 10 min**. Close diagnostics and wait for the displayed next
   delivery time. Listen and check that exactly one panel returns.
3. Choose **Done**. Reopen diagnostics and confirm the reminder is completed
   with no next delivery. Use **Reconcile now** and check again after the first
   possible follow-up at five minutes.
4. Schedule another sample and choose **Pause reminders** from the tray before
   its deadline. Wait past the deadline and verify silence and no panel. Choose
   **Resume reminders**, then verify delivery and explicitly quit from the tray.
   Reopen the executable and verify the stored reminder states.
5. For restart recovery, schedule a new sample, quit before its deadline and
   restart shortly after the deadline. Reconcile twice and check for one
   presentation. Complete the item before starting the sleep test.
6. For physical sleep, schedule a fresh sample and choose **Apple menu → Sleep**
   before the deadline. Wake and unlock after the deadline. Record elapsed time
   to the first panel and audible output, allowing up to 60 seconds for the
   timer fallback. Confirm a single presentation, and repeat with a deadline
   more than 30 minutes old to check overdue handling. Keep a separate record of
   lock-screen behavior. Brahm cannot speak while the device is asleep.
7. Repeat the panel checks with available additional displays, Spaces and
   fullscreen apps. Explicitly focus the panel and verify all actions by
   keyboard and VoiceOver. Record monitor and focus behavior separately.

A busy Mac may delay a scheduled probe. Delivery is deliberately limited to one
spoken item and one reused panel per reconciliation pass. Simultaneous claims
remain visible in the diagnostics list. Pause applies to the current process.
The retry interval and snooze duration are the real spike intervals. Quiet
hours and calendar recurrence are outside this probe.

## Owner walkthrough for two-way voice

Build a local debug app bundle from the spike directory using the same
locked toolchain and npm dependencies described above.

```sh
npm run tauri -- build --debug --bundles app --config '{"bundle":{"active":true}}' -- --locked
codesign --force --sign - "target/debug/bundle/macos/Brahm Tauri Feasibility.app"
codesign --verify --strict "target/debug/bundle/macos/Brahm Tauri Feasibility.app"
open "target/debug/bundle/macos/Brahm Tauri Feasibility.app"
```

1. Select **Push-to-talk** and **English (US)**. Schedule the synthetic
   reminder for 30 seconds, leave audio enabled, and wait for the floating
   reminder and audible prompt.
2. Choose **Talk**, which requests microphone and Speech Recognition access
   on first use. Wait for **Listening · Mic on** and say “Remind me after 30
   minutes.” Choose **Finish reply**. After permissions exist, the alternative
   **Hold to talk (Space)** control starts on press and sends on release.
3. Confirm **Snooze saved · Mic off** and listen for “I'll remind you in 30
   minutes.” If a low-confidence prompt appears, record that manual review
   was needed, verify its proposed delay and choose the confirmation button.
   Check **Local reminders** for a next delivery 30 minutes after the saved
   action. Quit and relaunch to verify that date persists.
4. After the manual test passes, choose **Allow an automatic 8-second reply
   after reminders** and schedule a fresh test. Verify Mic off throughout
   reminder playback, Mic on only after playback finishes, then repeat the
   phrase and verify the same saved deadline and audible confirmation.
5. Run separate reminders for silence (wait beyond the eight-second
   window), an ambiguous phrase (“remind me at five”), cancellation with
   Escape or **Cancel reply**, and **Stop speech** before playback ends.
   Verify the deadline stays unchanged, the mic is off afterward, and
   stopping playback does not start automatic listening. Try the 30-minute
   Snooze button as a keyboard-accessible fallback.
6. Test microphone and Speech Recognition denial separately using macOS
   System Settings or a test account. Record the denial status and verify
   button actions still work. Repeat the English test without network access
   when practical. Select Hindi (India) to check locale reporting. The
   owner Mac reported no offline Hindi asset in the preflight.
7. Record actual recognition, elapsed times, and process CPU and memory
   using the [measurement guidance](../../docs/17-cross-platform-feasibility.md#phase-1b-two-way-voice).
   Record permission and output observations without retaining audio or
   transcripts.

The default mode on each launch is **Voice output only**. For TCC
permission tests, use the same locally signed bundle and launch path.
Any signing or permission error should be recorded with its exact dialog
or status.
