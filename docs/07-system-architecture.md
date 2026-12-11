# System architecture

Recommend a single Swift app target with native SwiftUI views, an AppKit presenter for floating panels, a menu bar scene and package-free infrastructure. Start with modules as folders and extract build targets only where test or dependency boundaries benefit. Phase 1 targets macOS 14 Sonoma. Apple Silicon is the primary verification platform.

```mermaid
flowchart LR
  UI[SwiftUI and AppKit surfaces] --> CMD[Application commands]
  LIFE[Lifecycle and timer signals] --> ENG[Scheduler and policy]
  CMD --> ENG
  EK[EventKit adapter] --> SYNC[Snapshot reconciliation]
  SYNC --> ENG
  ENG --> DB[(SwiftData store)]
  ENG --> OUT[Delivery coordinator]
  OUT --> SPEECH[System speech]
  OUT --> PANEL[Panel and optional notifications]
  AI[P1 intent provider] --> CMD
```

| Boundary | Responsibility |
|---|---|
| Domain | Value models, recurrence, time-zone resolution, transitions and delivery policy. Depend on Foundation and injected clock/calendar inputs. |
| Application/core | Single engine actor owns command ordering, rearming, reconciliation, attempt claims and revisions. One isolated persistence writer serializes commits. Pure policies are unit-testable. |
| Persistence | SwiftData model, explicit saves, schema versions and fetches for active deadlines. Pass immutable snapshots across isolation boundaries. Evaluate SQLite only if transaction or migration tests expose a concrete limitation. |
| Platform services | AppKit panel and SwiftUI on the main actor, AVSpeechSynthesizer behind a cancellable delivery interface, NSWorkspace wake signals, SMAppService registration and UserNotifications optional visual fallback. |
| Integration | EventKit store scoped to its adapter. Convert OS objects to snapshots before reconciliation. One scheduler consumes both local and imported records. |
| Features | Screen state, typed actions and accessible rendering. UI and future intent services use the same command validation path. |

Use async/await and generation checks after suspension points. Persist state before side effects. Derive timers and speech queues from committed work, then invalidate on schedule revision. Keep snapshots bounded. XCTest is the baseline for domain, persistence and UI tests. Agent or login helpers are outside P0. Platform behavior and references are listed in [open decisions](16-open-decisions.md).
