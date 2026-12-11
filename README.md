# Brahm

Traditional reminders tell you what to do. Brahm helps you actually get it done.

Brahm is a planned cross-platform desktop assistant for people who miss visual reminders while working. It pairs spoken reminders with an accessible floating panel, quick snoozes and bounded follow-ups. Users can create reminders locally or opt in to spoken delivery for selected Apple Reminders lists.

The proposed MVP is local-first. It includes native reminder management, basic recurrence, system speech, Gentle and Persistent modes, quiet hours, wake recovery, a tray or menu bar where supported, and basic activity history. Apple Reminders is the only planned MVP integration and is available on macOS subject to validation. Its recommended initial scope is read-only import with local delivery controls. Two-way voice for bounded reminder actions is in the MVP, with push-to-talk, opt-in conversation and output-only modes. Broader natural-language commands and task shortcuts follow in P1.

**Status** · Cross-platform architecture and Phase 1 feasibility. Brahm targets macOS and Windows first, with Linux as a secondary platform. The shared stack is Tauri v2, React, TypeScript and Rust with SQLite. See the [spike instructions](spikes/tauri-feasibility/README.md) and [platform validation matrix](docs/18-platform-validation-matrix.md). Production implementation remains gated on owner review.

## Historical macOS research

On a Mac running macOS 14 or newer with Xcode 15 or newer, run `open spikes/BrahmFeasibility/BrahmFeasibility.xcodeproj` from the repository root. Select **BrahmFeasibility → My Mac**, then use Command-R to run and Command-U to test. The [validation checklist](docs/18-manual-validation-checklist.md) contains exact CLI commands, signing steps and test-list setup.

## Documentation

1. [Product requirements](docs/01-product-requirements.md)
2. [Feature specifications](docs/02-feature-specifications.md)
3. [User flows](docs/03-user-flows.md)
4. [Information architecture](docs/04-information-architecture.md)
5. [Design system](docs/05-design-system.md)
6. [Screen specifications](docs/06-screen-specifications.md)
7. [System architecture](docs/07-system-architecture.md)
8. [Data model](docs/08-data-model.md)
9. [Reminder engine](docs/09-reminder-engine.md)
10. [Integrations](docs/10-integrations.md)
11. [Voice and AI](docs/11-voice-and-ai.md)
12. [Security and privacy](docs/12-security-and-privacy.md)
13. [Edge cases](docs/13-edge-cases.md)
14. [Testing and acceptance](docs/14-testing-and-acceptance.md)
15. [Implementation plan](docs/15-implementation-plan.md)
16. [Open decisions](docs/16-open-decisions.md)
17. [Historical macOS feasibility report](docs/17-macos-feasibility-report.md)
18. [Historical macOS checklist](docs/18-manual-validation-checklist.md)
19. [Architecture decisions](docs/19-architecture-decisions.md)
20. [Cross-platform feasibility report](docs/17-cross-platform-feasibility.md)
21. [Platform validation matrix](docs/18-platform-validation-matrix.md)
