# Cross-platform feasibility

Brahm is a local-first assistant that speaks reminders when platform support is available, provides actionable visual reminders and follows up within a user-controlled limit. Phase 1 is an isolated diagnostic spike. The owner later approved production foundation work. See the [production status](20-production-desktop.md) for current findings.

## Environment and toolchain

The Cloud machine is Debian 13 x86_64 with Node 24.22.3 and npm 11.19.1. A temporary Rust 1.100.1 toolchain was installed under `/tmp` from the checksum-verified Rustup distribution. Both lockfiles are committed. The resolved spike uses Tauri/CLI 2.13.0, Vite 7.3.8 and rusqlite 0.37 with bundled SQLite.

The base machine lacked GLib, GTK3, WebKitGTK 4.1 and AppIndicator development metadata. The first `cargo check --locked -p brahm-tauri-feasibility` stopped at `glib-2.0.pc`. Debian APT packages were downloaded through signed repository metadata and extracted under `/tmp` without a system installation. The extracted dependency metadata reported GLib 2.84.4, GTK 3.24.49, WebKitGTK 2.52.6 and Ayatana AppIndicator 0.5.94. The shell had no configured graphical display. A virtual X11 display was used for a later startup probe. The Tauri docs website request returned a proxy 403, but its official GitHub source was available. [Tauri prerequisites source](https://github.com/tauri-apps/tauri-docs/blob/v2/src/content/docs/start/prerequisites.mdx)

## Verification record

| Layer | Status and evidence |
|---|---|
| Shared Rust and SQLite | PASS. `cargo test --locked -p brahm-feasibility-core` runs five tests covering deadlines, bounded follow-ups, stale actions, completion, simulated recovery, SQLite reopen and mock speech. |
| Frontend | PASS. `npm ci` and `npm run build` completed TypeScript checking and the Vite production bundle. Frontend behavioral tests remain outside this spike. |
| Linux native | PASS. With extracted Debian dependencies, `cargo check --locked -p brahm-tauri-feasibility` and `npm run tauri -- build --debug --no-bundle -- --locked` succeeded. The output was an x86-64 ELF and all linked libraries resolved with the local library path. |
| Native CI builds | PASS. GitHub Actions built unbundled debug executables on macos-15, windows-2025 and ubuntu-24.04. The shared frontend and Rust job also passed. [CI run](https://github.com/yagyaXsen/Brahm/actions/runs/48768052322) |
| Linux virtual-display startup | BLOCKED. Under Xvfb, WebKitGTK terminated the process (exit 133) while spawning its hardcoded system-path `WebKitNetworkProcess`. Workspace-local libraries enabled linking but the helper was absent from its expected system location. No IPC or UI behavior was verified. |
| Device runtime | MANUAL VALIDATION REQUIRED. Compilation does not exercise a WebView, tray host, monitor layout, session or audio output. |

## Scope and limitations

- Typed Tauri IPC connects the React diagnostic view to the Rust store. The primary and overlay views get different capability allowlists. SQLite lives in the spike’s app-data directory. The initial migration is transactional and the core refuses a newer database version.
- A durable deadline and unique claim plus schedule update commit before an overlay request. Only one panel is requested per reconciliation pass; other claims are visible in the main list. Stale UI actions are rejected. A crash after claim commit can suppress a presentation that never happened. Older deadlines become overdue, and multiple elapsed retry slots within the window coalesce. No exactly-once guarantee applies to physical output.
- The driver lives outside React, sleeps up to 60 seconds, wakes after mutations or explicit reconciliation, and rereads wall time. Reopen behavior is tested with SQLite; physical wake signals and session-lock handling are deferred native work.
- The tray offers Hide, Open, Pause, Resume and Quit. On macOS with a tray, close hides the main window and Dock reopen restores it when no windows are visible. Other configurations retain the minimize fallback. The floating window requests always-on-top and no initial focus. Focus, positioning, dismiss and multiple-display behavior depend on the OS.
- The shared core tests use mock speech. On macOS the desktop also starts local system speech for the sample and the first valid claim per pass. Windows and Linux use visual delivery. The official Tauri autostart plugin documents enable, disable and status for macOS, Windows and Linux. For production, compare its behavior with the intended packaged app and native approval flow. Keep registration behind an explicit user action and narrowly scoped Rust command. This spike makes no registrations. Native notifications, secure credential storage and EventKit remain device-dependent follow-on probes.
- CSP and generated command permissions are scoped to bundled local windows. The shell exposes no generic process, file or SQL command. Production adapters must preserve that boundary.
- The earlier Swift Xcode project and its [historical report](17-macos-feasibility-report.md) remain available for macOS-specific research. They still require native validation.

See the [Mac build commands](../spikes/tauri-feasibility/README.md) and [manual device tests](18-platform-validation-matrix.md).

Autostart API reference · [Tauri plugin source](https://github.com/tauri-apps/plugins-workspace/tree/v2/plugins/autostart).


## Phase 1B local macOS record

Tested on 11 December 2026 in an Aqua session on an Apple M3 Mac (Mac15,3,
8 GB RAM), macOS 27.2.1 build 26B131, arm64. Apple Command Line Tools, Apple
clang 21.0.0 and macOS SDK 27.2 were present. The default Rust and Cargo
binaries already reported the requested 1.100.1. Rustup's version-named alias
needed a toolchain refresh that the sandbox blocked. The existing 1.100.1
installation was used. The system Node was 26.5.0. A temporary direct Node
24.24.0 arm64 installation used the installed npm 11.17.0. The npm wrapper
installer failed with npm's script-approval error, so the architecture-specific
binary package was installed directly. The network-restricted shell could
not resolve npm or Cargo registries. Approved fetches completed without
changing either lockfile.

| Local check | Status and evidence |
|---|---|
| TypeScript and Vite | PASS · `npm ci`, `tsc --noEmit` and locked Vite 7.3.8 production bundle. TypeScript 5.9.3 and Tauri API/CLI 2.13.0. |
| Core and SQLite | PASS · Six locked Rust tests with rusqlite 0.37.0 and bundled SQLite. Coverage includes simultaneous claims, elapsed time across the UTC instant of US spring DST, stale actions, snooze, completion, bounded retries, simulated recovery, reopen and mock speech. Calendar recurrence is outside this probe. |
| Native compilation | PASS · Locked unbundled debug build produced the arm64 executable. A separate local debug app bundle was built for native automation discovery. |
| Native process and app-data SQLite | PASS · Executable launched and created the isolated 20,480-byte database. Read-only inspection returned schema version 1 and `quick_check=ok`. |
| Visible startup and native WebView-to-Rust IPC | BLOCKED · Desktop automation could not discover the unbundled binary and was denied access to the debug bundle. UI command responses and visible controls require owner confirmation. |
| Speech, tray and complete reminder flow | MANUAL VALIDATION REQUIRED · Run the owner checklist, including the 30-second background delivery, 10-minute snooze, second audible delivery, Done and obsolete follow-up check. |
| Physical sleep, lock, focus, multi-display and fullscreen | MANUAL VALIDATION REQUIRED · Core tests inject time. Native sleep/wake and window behavior require the Mac session owner. |
| Quiet hours, Apple Reminders and login registration | NOT TESTED · Quiet hours are unimplemented. The historical Swift read-only and opt-in login probes were reviewed without activating them. |

The routine scheduler waits for the nearest deadline or mutation with a
60-second reconciliation cap. Speech exit polling runs at 200 ms only when a
speech process is active. The diagnostic UI may refresh on the idle
reconciliation pass. Native power events and lock-state suppression remain
open. An abrupt app termination can leave a speech child until the current
utterance ends. Explicit quit stops and reaps it.

Windows device coverage still needs Windows 11 SpeechSynthesis/SAPI, the
notification area, overlay focus and power/WTS resume behavior. Linux needs a
supported speech service such as Speech Dispatcher, AppIndicator host coverage,
Wayland and X11 focus behavior, and a system-installed WebKitGTK 4.1 and helper
processes. Prior CI evidence applies to its recorded revision.

Owner walkthrough and timings are in the [spike README](../spikes/tauri-feasibility/README.md#macos-phase-1b-device-checks).

### Resource measurements

One unbundled debug launch against the initialized, empty spike database.
The first `lsof` observation of the open SQLite file was 2.22 seconds after
launch. This includes polling overhead and does not measure when the WebView
becomes interactive. The main process measured 104.4 MiB RSS and 58.0% CPU
at that observation. Four subsequent macOS `ps` samples were:

| Elapsed | Main-process CPU | Main-process RSS |
|---|---:|---:|
| 17 s | 7.6% | 48.2 MiB |
| 33 s | 4.7% | 59.6 MiB |
| 48 s | 1.8% | 43.8 MiB |
| 63 s | 7.5% | 43.2 MiB |

These point samples include residual startup activity and exclude WebKit
helpers, which were not attributed to an individual app. The last sample was
near the idle reconciliation interval. A single run cannot attribute that
CPU sample to the scheduler or establish sustained idle CPU. Hidden-window
and active-speech memory remain MANUAL VALIDATION REQUIRED. Compare repeated
samples of the main process and its attributable WebKit and speech processes
with the dashboard open, hidden and speaking.

## Owner-reported macOS device results

The owner reported PASS for application startup, audible voice playback,
Stop speech, scheduled delivery, background execution, floating reminder,
menu bar, snooze, completion, pause and resume, restart recovery, and physical
sleep and wake. These twelve observations apply to the Phase 1B output-only
spike. The prior tool-side desktop control restriction remains part of the
earlier automated record. Windows and Linux device behavior remains unverified.

The foundation push and PR workflows for `a1dd6de` both finished successfully.
The cancelled macOS check no longer blocks the recorded foundation build.
[Push workflow](https://github.com/yagyaXsen/Brahm/actions/runs/48792216442) · [PR workflow](https://github.com/yagyaXsen/Brahm/actions/runs/48792225230)

## Phase 1B two-way voice

| Option | Evidence and trade-off |
|---|---|
| Apple Speech and AVAudioEngine | Selected for the macOS 14+ spike. System frameworks add no bundled model or external runtime. Local capability probe on macOS 27.2.1 returned `available=true, onDevice=true` for `en-US` and `available=true, onDevice=false` for `hi-IN`; the OS reported the Hindi asset missing. Capture requires microphone and speech usage strings and permission. [Apple on-device request](https://developer.apple.com/documentation/speech/sfspeechrecognitionrequest/requiresondevicerecognition) |
| Apple SpeechAnalyzer | Candidate for newer macOS versions. Its on-device modules use system-managed assets and require a newer OS than the spike baseline. Evaluate supported locales and explicit asset installation. [Apple asset inventory](https://developer.apple.com/documentation/speech/assetinventory) |
| whisper.cpp | MIT C/C++ runtime with offline multilingual models including English and Hindi. Upstream lists tiny at 75 MiB disk and about 273 MB memory and base at 142 MiB disk and about 388 MB memory before capture and app overhead. Quantization is available. VAD has a separate model. Package binaries and licensed model assets per OS/architecture and benchmark short commands before selecting it. [Upstream README](https://github.com/ggml-org/whisper.cpp) |
| Vosk | Offline streaming candidate with Apache-2.0 small English (40 MB US or 36 MB Indian English) and Hindi (42 MB) models. Upstream cites about 300 MB runtime for small models generally. A constrained grammar could help with short commands. Separate language models and native-library packaging need testing, especially for mixed Hindi/English. [Model catalogue](https://alphacephei.com/vosk/models) |

The probe buffers microphone audio for one native request and consumes only
its final transcript in Rust. The accepted grammar is intentionally small.
A low-confidence result can offer a specific visual action for confirmation.
A spoken skip also requires confirmation. Start takes the approved simple
Done path. Relative reschedule changes the one persisted reminder deadline.
Explicit date/time and series changes need clarification and a future editor.
The Hindi fixture covers a narrow command subset only. No models were
downloaded for the probe.

Capture runs for up to eight seconds, then allows up to two seconds for
finalization. A pending OS permission prompt has a separate 30-second
session expiry. The probe has a hard timeout and supports immediate release
or cancellation. It has no separate acoustic VAD or silence-end tuning.
A replacement reminder or a pause invalidates capture. Automatic
conversation is process-local opt-in, requires previously granted OS
permissions and starts after successful reminder playback exit. Preview and
confirmation playback cannot open a conversation. The microphone is off
during parsing, persistence and confirmation. The existing speech-monitor
poll runs only while its speech process is active. Recognition uses callbacks,
and the spike retains no audio and logs no transcripts.

**PASS** · Locked macOS build, strict verification of the locally ad-hoc
signed app bundle with both permission strings, local English offline
capability, and eleven Rust tests covering the core and simulated callbacks. **UNAVAILABLE ON THIS MAC** · Hindi
offline capability. **MANUAL VALIDATION REQUIRED** · Actual microphone input,
permission and denial prompts, audible confirmation, the automatic listening
window, and session CPU, memory and latency. No two-way capture performance
was measured. Desktop control of the signed bundle timed out. During the owner run, record Talk-to-Mic-on and release-to-Saved
latency, and sample the main app, attributable speech services, and WebKit
processes before capture, during capture and after confirmation. Record OS,
locale, app build, sample count and median/range. Repeat offline and compare
with an output-only baseline. Keep conversation approval as the production
foundation gate.

## Standalone release scope

The feasibility spike is evidence for the standalone MVP. Historical Swift
EventKit research stays available for post-MVP work. Current CI built the
shared frontend and native macOS, Windows and Linux targets for `73b3603`.
This adds build evidence. The Mac owner results still apply to the earlier
output-only workflow. Relaunching the locally signed Milestone B bundle
confirmed native process startup and SQLite schema version 2 with a clean
integrity check. Native microphone action validation remains open.
[Milestone B CI](https://github.com/yagyaXsen/Brahm/actions/runs/48873275993)

## Owner-reported two-way voice evidence

The owner confirmed the core two-way voice interaction works on macOS in the
isolated spike. This is an owner-reported result. No separate result was
reported for microphone timeout, offline transcription, automatic
conversation, permission denial or the exact saved deadline. The earlier
capability-only observation for offline English still applies. Windows and
Linux device behavior remains unverified.
