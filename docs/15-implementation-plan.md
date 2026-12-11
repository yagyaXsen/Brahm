# Implementation plan

Phases 0 and 1 cover the architecture revision and isolated technical spike. Phase 2 requires owner approval after reviewing native device evidence. macOS is first for manual validation. Windows is a primary platform with independent build and device gates.

| Phase | Deliverable and exit check |
|---|---|
| 0 · Cross-platform design | Update the original planning package, preserve Swift research, agree on shared and OS-specific boundaries. |
| 1 · Technical feasibility | Tauri diagnostic shell, SQLite and Rust scheduler, speech contract, tray, overlay and recovery probes. Verify shared logic, frontend build, native compilation and device behavior separately. |
| 2 · Production foundation | Production Tauri project, shared layout/navigation, settings and onboarding. Validate background lifecycle on primary platforms before depending on it. |
| 3 · Reminder management | CRUD, data migrations, recurrence, search, filters and activity retention. |
| 4 · Production engine | Durable recovery, quiet hours, serialized voice, actionable panel and snooze/reschedule/follow-ups. |
| 5 · Platform adapters | macOS and Windows native tests, Linux compatibility and graceful fallback. |
| 6 · External integrations | Read-only EventKit, provider contracts, identity reconciliation, permissions and duplicate prevention. Assess future providers separately. |
| 7 · Conversational features | MVP push-to-talk and opt-in bounded conversation for deterministic reminder intents. Task shortcuts and broader context are later work. |
| 8 · Quality and packaging | Resource benchmarks, accessibility, reliability, security and OS-specific packaging verification. |

Use the [platform matrix](18-platform-validation-matrix.md) for Phase 1 sign-off. Resolve native feasibility blockers or approve a documented fallback before starting the production foundation.
