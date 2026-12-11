# Brahm

**Traditional reminders tell you what to do. Brahm helps you actually get it done.**

Brahm is a cross-platform, local-first AI voice reminder and personal
accountability assistant designed to turn ordinary reminders into short,
interactive conversations. Visual notifications are easy to dismiss or
forget. Brahm brings the reminder into the moment with system speech, accepts
a reply, and follows up within limits you control.

> **Brahm** · “It's time for your daily coding practice.”
>
> **You** · “Remind me after 30 minutes.”
>
> **Brahm** · “Sure, I'll remind you in 30 minutes.”

This example shows a planned standalone MVP interaction. The owner confirmed the core macOS voice interaction in the feasibility spike. Production device validation is pending.

## Project status

Product planning and the cross-platform architecture are complete. The initial
Tauri spike is complete and includes SQLite-backed test reminders, scheduling,
a floating panel, a tray or menu bar, and cancellable native macOS speech.
Six Rust and SQLite tests passed in the initial validation. The latest
Milestone B local run passed eleven tests, including simulated recognition
callbacks. The owner reported twelve macOS device checks passed for the
output-only spike. The separate production desktop project is in development.

| Platform | Priority | Evidence |
|---|---|---|
| macOS | Primary | Native build, plus owner-reported startup, audible playback, scheduling and recovery checks for the output-only spike. Core two-way interaction owner-confirmed in the spike. Production runtime and native edge cases are pending. |
| Windows | Primary | Native CI build passed. Device behavior awaits validation. |
| Linux | Secondary | Native CI build passed. Device behavior awaits validation. |

[Platform validation matrix](docs/18-platform-validation-matrix.md) · [Feasibility report](docs/17-cross-platform-feasibility.md)

## Standalone MVP

- Create, edit and delete local reminders with dates, times and recurrence.
- Receive spoken reminders and use bounded two-way voice to snooze,
  reschedule, complete or skip an occurrence. Every action also has a
  keyboard-accessible visual path.
- Configure voice preferences, quiet hours and bounded automatic follow-ups.
- Run in the background, use the tray or menu bar, and recover eligible missed
  reminders after restart or sleep.
- Review upcoming, overdue and completed items. The core works offline with
  local data, without an account or cloud infrastructure.

**Future integrations** follow validation of the standalone app. Apple
Reminders, Google Calendar, Google Tasks, Todoist, Microsoft To Do and Outlook
Calendar are deferred. Onboarding requires no provider connection.

## Design

The desktop-first **Obsidian × Silver × White** design pairs independent dark
and light themes with Geist and Geist Mono. Pulse Ring indicates voice state
in the primary surfaces, and Capsule Wave covers compact interactions. The
Claude design handoff includes 23 rendered boards and 90 SVG assets.

![Today screen design preview](design/references/screenshots/01-Main.png)

*Design preview of Today from the prototype.* [Approved handoff](design/DESIGN-HANDOFF.md) · [Conversation design preview](design/references/screenshots/18-Conversation.png) · [Upcoming design preview](design/references/screenshots/02-Upcoming.png)

## Architecture

Tauri v2 hosts a React and TypeScript UI built with Vite. Rust owns scheduling,
validated actions and SQLite persistence. Narrow operating-system speech
adapters keep platform-specific behavior outside the shared reminder engine.

## Roadmap

1. Two-way voice feasibility
2. Production application foundation
3. Standalone reminder management
4. Production voice and reminder engine
5. Approved desktop UI implementation
6. Cross-platform validation and standalone product polish
7. External reminder integrations
8. Advanced AI capabilities

## Run the desktop app

Use Node 24, Rust 1.100.1, and the platform prerequisites listed in the
[spike setup](spikes/tauri-feasibility/README.md). From the repository root:

```sh
npm ci
cargo test --locked -p brahm-reminders
npm run tauri -- dev
npm run tauri -- build --debug --no-bundle -- --locked
```

On macOS, use a bundle for microphone permission checks:

```sh
npm run tauri -- build --debug --bundles app -- --locked
codesign --force --sign - "target/debug/bundle/macos/Brahm.app"
open "target/debug/bundle/macos/Brahm.app"
```

[Production foundation and validation status](docs/20-production-desktop.md)

## Run the macOS feasibility spike

Use macOS 14 or newer, Apple Command Line Tools or Xcode, Node 24, and Rustup.
Run from the repository root:

```sh
cd spikes/tauri-feasibility
rustup toolchain install 1.100.1 --profile minimal --component rustfmt
rustup override set 1.100.1
npm ci
cargo test --locked -p brahm-feasibility-core
npm run tauri -- build --debug --no-bundle -- --locked
./target/debug/brahm-tauri-feasibility
```

This launches the experimental diagnostic app. Use the signed-bundle steps
for microphone permission and recognition tests. [Spike prerequisites and owner walkthrough](spikes/tauri-feasibility/README.md)

## Documentation

- [Product requirements](docs/01-product-requirements.md) and [implementation roadmap](docs/15-implementation-plan.md)
- [System architecture](docs/07-system-architecture.md) and [reminder engine](docs/09-reminder-engine.md)
- [Voice behavior](docs/11-voice-and-ai.md) and [approved voice interaction specification](design/VOICE-INTERACTION-SPEC.md)
- [Design handoff](design/README.md) and [platform validation](docs/18-platform-validation-matrix.md)
- [Historical Swift research](docs/17-macos-feasibility-report.md) and its [macOS setup and test checklist](docs/18-manual-validation-checklist.md)
