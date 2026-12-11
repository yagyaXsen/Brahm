# Architecture decisions

## ADR 01 · Isolate the native spike

**Context** · Feasibility must establish OS behavior without committing production UI or data architecture.
**Decision** · Use a standalone SwiftUI/AppKit macOS 14 project with local signing, a separate bundle ID, a SwiftData store and no external dependencies.
**Alternatives and reasoning** · A production target would bind experiments to shipping code. A command-line probe would miss windows, permission UI and login behavior.
**Consequences** · Future production code takes validated patterns selectively. No production account, cloud, speech-input or AI infrastructure is introduced.
**Verification** · Locally authored, native build and sandbox behavior blocked in Linux.

## ADR 02 · Persist deadline and claim before side effects

**Context** · Timer, wake and restart events can observe the same due item. A crash can occur between state updates and system output.
**Decision** · Keep one isolated writer and persist a unique claim per occurrence generation and ordinal before requesting panel/speech. Keep an uncertain claim after a crash.
**Alternatives and reasoning** · Writing after the side effect risks duplicate speech. Replaying a claim guarantees an attempt to deliver again but may repeat an audible prompt.
**Consequences** · A crash can suppress a prompt that was never heard. Keep it inspectable and allow distinct eligible follow-ups.
**Verification** · Deterministic tests authored. XCTest and interrupted-process confirmation are pending.

## ADR 03 · Bound delivery and recovery

**Context** · Backlogs and simultaneous due times can overwhelm or interrupt users.
**Decision** · Serialize speech, reuse one panel and limit recovery speech to one item per pass. Persist snoozed deadlines. Use 30 minutes as the experimental catch-up default. P0 defaults remain 10-minute snooze and 5/15/30-minute follow-ups, with no more than three.
**Alternatives and reasoning** · Continuous polling or deliberate sleep prevention add resource costs. Unbounded replay creates bursts.
**Consequences** · Users inspect overdue and silent catch-up entries in the diagnostics window. The spike uses faster retry offsets to exercise the flow.
**Verification** · Sleep, lock, shutdown, timer drift, workspace signals and delivery behavior require a Mac.

## ADR 04 · Keep the EventKit adapter read-only

**Context** · Read access can require system-level full permission. Timing and recurring identifiers vary by source.
**Decision** · Fetch only the selected test list, classify raw component availability, dedupe by local identifier within a snapshot and expose external identity for comparison. Implement no EventKit write commands and no imported scheduling in the spike.
**Alternatives and reasoning** · Immediate import or write-back would depend on unverified timing, identity and recurrence behavior.
**Consequences** · Source events remain visible for analysis. Completion write-back remains deferred.
**Verification** · Entitlements, permission UI, recurring slots, deletion and stable identity require native observation.
