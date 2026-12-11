# Implementation plan

Milestone A established the cross-platform architecture, reconciled the
approved design, and recorded standalone-first scope. Milestone B focuses
on actual two-way voice feasibility. Production foundation work requires
owner approval after reviewing the microphone-to-persisted-action evidence.

| Order | Deliverable and exit check |
|---|---|
| 1 · Two-way voice feasibility | In the isolated Tauri spike, validate offline microphone capture, recognition, revision-checked snooze, persisted deadline and spoken confirmation. Test push-to-talk before opt-in conversation. |
| 2 · Production application foundation | Create a separate Tauri project with typed IPC, SQLite migrations, shared shell, lifecycle and platform adapter boundaries. |
| 3 · Standalone reminder management | Implement local create, edit, delete, recurrence, occurrence actions, search, filters and activity. |
| 4 · Production voice and reminder engine | Ship bounded two-way voice, a keyboard fallback, quiet hours, serialized speech, recovery and follow-ups. |
| 5 · Approved desktop UI | Implement the approved design and verify responsiveness, keyboard access, screen readers, dark/light themes and desktop behavior. Scope onboarding to local use. |
| 6 · Cross-platform validation and polish | Verify standalone workflows offline. Use independent macOS and Windows device gates and assess Linux separately. Measure startup and idle resources, and verify packaging. |
| 7 · External reminder integrations | Begin only after the standalone product is functional, reliable and validated. Keep provider contracts separate and assess authorization, sync and identity by provider. |
| 8 · Advanced AI capabilities | Review broader natural-language workflows after standalone delivery, with independent scope and evaluation. |

[Platform matrix](18-platform-validation-matrix.md) · [Acceptance criteria](14-testing-and-acceptance.md)

## Repository structure

The current GitHub default is `feat/macos-feasibility`. The cross-platform
foundation and approved design landed through PRs #1 and #2 respectively,
with PR #2 targeting `feat/cross-platform-foundation`. After owner approval,
establish `main` from the reviewed cross-platform foundation as the stable
default, use feature branches for isolated milestones, and retain the
historical branches and pull requests.
