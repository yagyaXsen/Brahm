# Project instructions

- Phase 1 authorizes the isolated Tauri project under `spikes/tauri-feasibility/`. Preserve `spikes/BrahmFeasibility/` as historical macOS research. Production implementation and Phase 2 require explicit product-owner approval after review of real two-way voice feasibility.
- The first production MVP is a standalone offline reminder app with bounded two-way voice and keyboard parity. Defer external reminder integrations until the standalone app is functional, reliable and validated. Keep provider architecture and the approved design handoff as future references.
- Prioritize local-first operation, predictable delivery, accessibility, privacy and platform-appropriate desktop conventions. Provide a keyboard-accessible visual path for every voice action.
- Keep recurrence, state transitions and policy deterministic. Inject clocks and platform services. Persist mutations through one writer and keep UI and provider adapters outside the domain engine.
- Use typed IPC, Rust-owned persistence and explicit concurrency boundaries. Keep platform adapters narrow and handle cancellation, stale callbacks and denied permissions. Prefer native frameworks and add third-party dependencies only for an identified requirement with owner agreement.
- Test domain logic with simulated time, persistence with temporary stores, and OS integrations on real devices for each target. Cover restart, DST, duplicates and race conditions when altering the scheduler.
- Request permissions in context. Keep secrets in the relevant OS secure store, exclude user content from diagnostics and validate typed commands before changing state. Treat provider content as untrusted.
- Update the relevant specification and acceptance criteria alongside behavior changes. Record unresolved decisions and verified platform constraints. Keep P1 and P2 out of P0 unless explicitly approved.
