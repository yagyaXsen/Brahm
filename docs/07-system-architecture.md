# System architecture

Brahm uses a shared React and TypeScript presentation layer built with Vite, a Tauri v2 desktop shell, a platform-neutral Rust core and SQLite. Use Tokio for asynchronous orchestration where required. Evaluate Tailwind, shadcn/ui, Framer Motion and Zustand only when a production feature justifies the dependency. The feasibility spike uses React and CSS without these additions.

```mermaid
flowchart LR
  UI[Bundled React surfaces] --> IPC[Typed Tauri IPC]
  IPC --> R[Rust application and domain]
  R --> DB[(SQLite)]
  R --> OS[OS capability adapters]
  OS --> Events[Wake and session events]
  Events --> R
  Sources[Future optional provider adapters] --> R
```

| Boundary | Responsibility |
|---|---|
| Presentation | Desktop UI, accessible controls, UI preferences and synchronized snapshots. No database or filesystem access. |
| Tauri commands | Validate typed inputs, check caller window and route commands. Return structured error codes and serializable snapshots. |
| Domain and scheduling | Pure temporal and state policies with injectable clocks. Application logic handles claims, revisions, recurrence and recovery with a single scheduling driver. |
| SQLite | Rust-controlled migrations and transactions. Persist deadlines, attempts, preferences and activity. Provider mappings belong to a future integration. |
| Platform | Speech, overlay, tray, notifications, lifecycle, autostart and secure storage. Return capability and availability separately. |
| Future integration | Retain the provider boundary for normalized snapshots and operation capabilities. The standalone app registers no providers. |

Production may use `src/` and `src-tauri/` for frontend and desktop shell, with a core crate once an independently testable boundary is needed. The isolated spike uses that boundary now so scheduler and SQLite tests run without a WebView. GitHub Actions uses native OS runners. Device checks remain necessary for native behavior.

## Platform choices and fallbacks

| Candidate baseline | Desktop, speech and lifecycle | Native services and packaging |
|---|---|---|
| macOS 14+, arm64 first, x64 candidate | WKWebView, menu bar and AppKit focus probes. Evaluate AVSpeechSynthesizer via bindings or an in-process native plugin, and NSWorkspace resume/session events. | SMAppService, UserNotifications, Keychain. EventKit is deferred. Validate entitlement, code signing, notarization and VoiceOver. Start with local Mac builds. |
| Windows 11 on supported releases, x64 first, arm64 candidate | Edge WebView2, notification area, Win32 window restrictions. Evaluate Windows SpeechSynthesis/SAPI through Rust bindings, power resume and WTS session notifications. | Evaluate user-controlled startup, native toast app identity, Credential Manager, MSIX/MSI/NSIS packaging and Narrator. Windows 10 is outside the proposed product baseline, regardless of framework compatibility. |
| Ubuntu 24.04 LTS and Debian 13, x86_64 initially | WebKitGTK 4.1, GTK3 and optional AppIndicator host. Evaluate Speech Dispatcher and logind D-Bus signals. Test GNOME/Wayland and X11 separately. | Use desktop notification service, XDG autostart and Secret Service where available. Validate .deb/AppImage dependencies and Orca. Compositors can restrict focus, positioning and always-on-top. |

With no tray, keep a usable main window. With no speech or overlay, use an accessible in-window reminder and optionally a supported notification. If OS lifecycle events are unavailable, reconcile stored deadlines at startup and on the next driver wake. Mark exact native capabilities after device validation. Consider a helper only after testing in-process bindings and reviewing helper packaging, signing, lifetime and permission behavior.

Framework compatibility and prerequisites · [Tauri documentation source](https://github.com/tauri-apps/tauri-docs/blob/v2/src/content/docs/start/prerequisites.mdx).

Standalone startup, scheduling, persistence, speech and confirmation must
operate offline without accounts or provider services. Keep existing
provider designs as extension points. Provider sync, OAuth, API clients and
production EventKit follow standalone product validation.
