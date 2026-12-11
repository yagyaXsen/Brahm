# Brahm

Brahm is a planned native macOS assistant for people who miss visual reminders while working. It pairs spoken reminders with an accessible floating panel, quick snoozes and bounded follow-ups. Users can create reminders locally or opt in to spoken delivery for selected Apple Reminders lists.

The proposed MVP is local-first. It includes native reminder management, basic recurrence, system speech, Gentle and Persistent modes, quiet hours, wake recovery, a menu bar and basic activity history. Apple Reminders is the only planned MVP integration. Its recommended initial scope is read-only import with local delivery controls. Natural-language commands, push-to-talk and task shortcuts follow in P1.

**Status** · Phase 1 feasibility source and tests are prepared. Native build and runtime verification require macOS. Production implementation remains gated on owner review.

## Run the feasibility spike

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
17. [macOS feasibility report](docs/17-macos-feasibility-report.md)
18. [Manual validation checklist](docs/18-manual-validation-checklist.md)
19. [Architecture decisions](docs/19-architecture-decisions.md)
