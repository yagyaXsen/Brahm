# Cross-platform feasibility

Brahm is a local-first assistant that speaks reminders when platform support is available, provides actionable visual reminders and follows up within a user-controlled limit. Phase 1 is an isolated diagnostic spike. Production work remains gated on native validation and owner approval.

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
- The tray offers Hide, Open and Quit. Closing the main window minimizes to retain a discoverable entry point. The floating window requests always-on-top and no initial focus. Focus, positioning, dismiss and multiple-display behavior depend on the OS.
- The mock speech adapter is exercised only by tests and produces no sound. The desktop currently uses visual delivery. The official Tauri autostart plugin documents enable, disable and status for macOS, Windows and Linux. For production, compare its behavior with the intended packaged app and native approval flow. Keep registration behind an explicit user action and narrowly scoped Rust command. This spike makes no registrations. Native notifications, secure credential storage and EventKit remain device-dependent follow-on probes.
- CSP and generated command permissions are scoped to bundled local windows. The shell exposes no generic process, file or SQL command. Production adapters must preserve that boundary.
- The earlier Swift Xcode project and its [historical report](17-macos-feasibility-report.md) remain available for macOS-specific research. They still require native validation.

See the [Mac build commands](../spikes/tauri-feasibility/README.md) and [manual device tests](18-platform-validation-matrix.md).

Autostart API reference · [Tauri plugin source](https://github.com/tauri-apps/plugins-workspace/tree/v2/plugins/autostart).
