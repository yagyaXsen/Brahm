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

## ADR 08 · Use the macOS system speech command for Phase 1B

**Context** · The diagnostic spike needs local system speech with cancellation
and a measurable process outcome on the owner’s Mac.

**Decision** · Use a macOS-only `SpeechService` implementation around
`/usr/bin/say`. Pass reminder text through stdin, own and reap a single
child, and report failures without logging reminder content. Speech uses the
system voice and output level. A new request replaces in-flight playback.
Done and Snooze cancel playback owned by the acted-on reminder. Keep
`AVSpeechSynthesizer` from the Swift research as the candidate for an in-process
production adapter. Apple deprecates AppKit’s `NSSpeechSynthesizer`. [Apple speech API](https://developer.apple.com/documentation/appkit/nsspeechsynthesizer)

**Consequences** · Process exit provides a probe outcome. Owners must confirm
audibility and output routing directly. Windows and Linux retain visual
delivery while their adapters are evaluated.

**Decision for future probes** · Start with a narrow in-process EventKit bridge
that carries value snapshots and generation IDs across the Rust boundary.
Request full Reminders access when a user explicitly chooses import and enforce
read-only operation in Brahm. Validate signing, denial, list selection and
recurrence identity with the preserved Swift probe. Consider a helper only if
bindings or packaging require it. Evaluate `SMAppService.mainApp` in a
signed bundle for an explicit user-controlled login toggle, including OS
approval and de-registration. [Apple EventKit access](https://developer.apple.com/documentation/eventkit/accessing-the-event-store)

## ADR 09 · Adopt the approved design and validate two-way voice first

The foundation includes handoff commit `b2c7693` and the subsequent
owner-approved layout and motion decisions. The [handoff](../design/DESIGN-HANDOFF.md)
governs production screens. Bounded two-way voice enters the MVP with
keyboard parity, explicit automatic-listening opt-in and persisted
confirmation. The owner reported passing the twelve macOS output and
lifecycle checks. Production foundation work awaits review of real
microphone feasibility. [Validation matrix](18-platform-validation-matrix.md)

## ADR 10 · Probe on-device recognition on macOS

Use Apple Speech with AVAudioEngine in a narrow macOS adapter for the
first microphone probe. Request access on the deliberate Talk action and
require an on-device recognizer before opening capture. The Windows and
Linux spike keeps button actions. Compare local cross-platform engines
only after recording actual recognition quality, latency and resource
cost. [Feasibility evidence](17-cross-platform-feasibility.md#phase-1b-two-way-voice)

## ADR 11 · Validate the standalone app before provider integrations

**Decision** · The first production version owns reminder creation, editing,
deletion, recurrence, delivery, two-way voice, occurrence actions, recovery
and data locally. Onboarding requires no provider, account or connection.
Defer Apple Reminders, Google Calendar, Google Tasks, Todoist, Microsoft To
Do and Outlook Calendar until the standalone product is functional,
reliable and validated.

**Consequences** · Preserve the provider boundary, EventKit research and
approved Integrations design references for later. Standalone navigation
may omit Integrations or show it as coming later. No OAuth, provider sync,
external API clients or production EventKit belongs in the standalone
milestone. Start the production foundation after the owner reviews actual
two-way voice feasibility.

## ADR 12 · Separate the desktop product from the feasibility spikes

**Decision** · The production application uses `com.yagyaxsen.brahm` and an
independent `brahm.sqlite` store. The Tauri shell owns window lifecycle, typed
IPC and platform adapters. The reminder crate owns revision-checked
commands, recurrence, settings, and transactional SQLite claims. The React
application reads snapshots and sends typed intents.

**Consequences** · Feasibility data stays in its original profiles. Use a
main-window capability for data management and a narrower floating-window
capability for the current reminder and microphone interaction. The
desktop links directly to the approved token sheet and bundles licensed
Geist assets. The owner confirmed the core macOS two-way spike experience
and approved beginning the production foundation.
