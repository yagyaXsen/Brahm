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

## ADR 05 · Shared Tauri application

**Context** · macOS and Windows are primary targets. Linux is a secondary target. The earlier SwiftUI app model ties product UI, persistence and permissions to Apple APIs.

**Decision** · Use Tauri v2 with React/TypeScript and a Rust application boundary. Keep SwiftUI/AppKit feasibility sources as research for macOS behavior.

**Alternatives and reasoning** · Electron offers a consistent Chromium runtime and a mature desktop surface. Tauri uses system WebViews and lets the Rust scheduler own local state without a Node runtime in the app. Keep Electron as a fallback if measured WebView differences or native integration costs outweigh these benefits. SwiftUI remains valuable for Apple-specific research but would require a separate Windows UI.

**Consequences** · WebView2, WKWebView and WebKitGTK need separate rendering and accessibility checks. Package metadata and permission configuration are platform-specific.

**Verification** · See the current feasibility report and platform matrix.

## ADR 06 · Rust and SQLite

**Context** · The scheduler runs with closed windows and must recover durable deadlines on all platforms.

**Decision** · Rust owns policy and writes. SQLite groups a claim and deadline transition in one transaction with durable uniqueness. Keep the core testable without the Tauri shell.

**Alternatives and reasoning** · SwiftData ties the store to macOS. Frontend timers, Web storage and direct SQL IPC cannot provide the required ownership and lifecycle guarantees.

**Consequences** · Database versions and migration failures are part of the application contract. A claim written before output can lose audible delivery on a crash, but prevents replay of the same attempt.

**Verification** · See deterministic tests and their reported results.

## ADR 07 · Capability adapters

**Context** · Desktop hosts vary in tray presence, overlay control, speech, session events, login approval and credential storage.

**Decision** · Use small platform adapters where a feature crosses native APIs. Query actual availability, use visual fallback, and keep read-only provider data separate. The mock speech adapter tests the contract and produces no audio.

**Alternatives and reasoning** · Shared behavior with hardcoded platform assumptions would make unsupported paths fail opaquely. A helper per OS is a later option if bindings or plugins cannot support an API safely.

**Consequences** · Device evidence defines each supported capability independently. Neither a build nor a simulated resume proves desktop behavior.

**Verification** · Device validation pending per the platform matrix.
