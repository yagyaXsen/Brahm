# Testing and acceptance

Use Rust tests and injected wall/monotonic clocks, time-zone fixtures and fake delivery and provider adapters. Advance clocks explicitly. Use temporary SQLite stores for reopen, race, migration and failing-save tests. Test representative EventKit behavior on a disposable account/list on a supported Mac. Exercise frontend logic with Vitest where it adds value and verify tray, overlay, screen readers and permissions manually by platform. CI builds on independent OS runners. Benchmark startup and resources on each native target.

| Given | When | Then |
|---|---|---|
| Daily 13:00 series | Today's slot is skipped, completed or rescheduled | Tomorrow's slot keeps its nominal identity and time |
| Eligible reminder and two simultaneous wake signals | Both trigger reconciliation | One attempt claim is committed and at most one speech starts |
| Persistent item first presented at 13:00 | User dismisses and ignores it | Attempts are eligible at 13:05, 13:15 and 13:30 only under defaults |
| Pending retry | User acknowledges, completes or deletes as applicable | Future default follow-up stops and late callback is ignored |
| Snoozed source item | Authoritative snapshot shows completion | Snoozed deadline is cleared before delivery |
| Failed or partial fetch | Refresh ends | Local records are retained and stale status is shown |
| App running with window closed | A reminder is due | Menu bar remains active and reminder is presented |
| Optional permissions denied | User completes onboarding | Native create, playback where available and panel actions work |
| Multiple reminders overdue after wake | Reconciliation runs | Backlog is grouped, catch-up speech is bounded and missed items remain visible |
| Store save fails or migration cannot complete | Scheduler attempts a claim | No speech begins and error/recovery UI appears |
| VoiceOver and keyboard active | User creates, snoozes and completes | Focus is visible and action/status labels are announced |
| P1 ambiguous or stale model result | Validator runs | No mutation occurs until clarification and fresh confirmation |

Unit coverage also includes calendar gaps/overlaps, quiet hours across midnight, time changes, retry budget and expiry, Undo, imported conflict handling and intent schema. Integration coverage includes cancellation mid-playback, one-claim recovery, store migration, list toggles and permission revocation. Use [edge cases](13-edge-cases.md) as the regression matrix.

## Provisional engineering targets

Start benchmarks on Apple Silicon with macOS 14, an installed voice and 1,000 definitions. Repeat on representative Windows and Linux devices. Record OS, hardware, workload and instrumentation.

| Quality | Proposed target |
|---|---|
| Scheduling accuracy | p95 initial panel within 2 seconds of due while awake, eligible and idle, separate from grouped backlog |
| Speech responsiveness | p95 playback start callback within 2 seconds of eligible panel presentation with an idle audio queue |
| Startup | p95 usable menu bar within 2 seconds on warm launches |
| Resource use | Under 150 MiB steady idle footprint, under 1% of one core mean idle CPU over ten minutes, and no app polling wakeups with no due work |
| UI responsiveness | p95 command feedback within 250 ms for local actions under fixture workload |
| Data consistency | No duplicate speech claim for same attempt and no future slot lost on occurrence-only action in fault tests |
| Recovery | Reconcile eligible items within 5 seconds of wake signal or database readiness under fixture workload, with corrupt-store failure reported visibly |
| Accessibility | All P0 workflows reachable via keyboard and VoiceOver, including no-audio delivery |
| Maintainability | Deterministic engine suites require no platform services, wall-clock waits or network |
