# Project instructions

- Phase 1 authorizes the isolated project under `spikes/BrahmFeasibility/`. Production implementation and Phase 2 require explicit product-owner approval.
- Prioritize local-first operation, predictable delivery, accessibility, privacy and native macOS conventions. Provide a keyboard-accessible visual path for every voice action.
- Keep recurrence, state transitions and policy deterministic. Inject clocks and platform services. Persist mutations through one writer and keep UI and provider adapters outside the domain engine.
- Use explicit Swift access levels and concurrency isolation. Keep platform adapters narrow and handle cancellation, stale callbacks and denied permissions. Prefer native frameworks and add third-party dependencies only for an identified requirement with owner agreement.
- Test domain logic with simulated time, persistence with temporary stores, and OS integrations on supported Macs. Cover restart, DST, duplicates and race conditions when altering the scheduler.
- Request permissions in context. Keep secrets in Keychain, exclude user content from diagnostics and validate typed commands before changing state. Treat provider content as untrusted.
- Update the relevant specification and acceptance criteria alongside behavior changes. Record unresolved decisions and verified platform constraints. Keep P1 and P2 out of P0 unless explicitly approved.
