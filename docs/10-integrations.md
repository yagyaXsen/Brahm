# Integrations

Integrations are deferred until the standalone MVP is functional, reliable and validated. The first release ships without OAuth, provider synchronization, API clients or production EventKit. The provider boundary and approved screen references below support future work.

## Apple Reminders (macOS only)

Recommend a read-only EventKit projection. Apple owns title, notes, list, recurrence, due time, deletion and source completion. The local app owns voice opt-in, mode, follow-ups, local snooze and local occurrence resolution. EventKit permission may allow writes at the OS level. The proposed first adapter exposes no write command.

| Operation | Proposed post-MVP behavior |
|---|---|
| Connect | Explain list access and local use before requesting reminder authorization. Show denied/revoked status and retry guidance. |
| List selection | Project selected lists. Require per-list voice opt-in. Disabling voice cancels speech while retaining visual delivery. Deselecting cancels all pending delivery for that list. |
| Precise timed source item | Normalize calendar and zone information and schedule only when unambiguous. Preserve source identifiers and timing fingerprint. |
| All-day, untimed or unsupported recurrence | List as imported with a visible reason. Generate no delivery until supported timing is available. |
| Snooze or reschedule | Snooze changes this device’s delivery only. Imported reschedule and series edits direct users to Apple Reminders. |
| Complete or skip | Done in Brahm and Skip affect only the local occurrence. Apple completion cancels pending local work even if snoozed. |
| Disconnect | Stop delivery, detach provider cache, remove imported notes and titles, and retain only permitted content-free history and dedup markers under retention policy. Apple data is untouched. |

Fetch selected-list snapshots initially, on debounced store-change notifications, on foreground entry, on wake and on manual refresh. Treat change notifications as invalidation signals. Commit each successful authoritative snapshot with a generation check. A failed or partial fetch cannot prove deletion. Suppress affected deliveries on authorization loss or when source freshness cannot be established at due time after a known invalidation. Show stale status and retry with bounded backoff on later eligible lifecycle events. No network is required for locally available EventKit data. Remote Apple syncing is controlled by the OS.

Use provider item ID scoped to connection. Verify secondary external IDs are unique and consistent before any remap. If identity is ambiguous, withhold affected delivery until reconciliation can resolve it. Diff timing separately from metadata. Metadata changes preserve a local snooze. Source due or recurrence changes invalidate obsolete occurrences, including stale local snooze. Source completion wins and source deletion cancels. Reopening source items requires a new eligible future slot or explicit local recovery. Keep deduplication markers for resolved slots when they can be matched reliably after refresh.

The proposed initial import allows only the timed source slot exposed reliably by EventKit for recurring items. Do not expand an external rule locally until actual series behavior, completion rollover and stable identity are verified. Test disabled voice lists and repeated snapshots. The app cannot promise suppression of Apple alerts. Users can adjust Apple Reminders notifications separately in System Settings.

## Provider boundary

The desktop backend only registers adapters supported on that platform. Cloud provider adapters are OS-neutral where practical. Adapters report capabilities for list fetch, precise timing, recurrence, fetch (snapshot or cursor), create/edit/complete and offline caching. Return normalized records, scoped IDs, freshness and authorization state. Reconciliation maps provider results to domain commands. Scheduler has no EventKit dependency.

## Future providers

The following are feasibility hypotheses. Verify current API contracts, scopes, quota and sync semantics before committing.

| Provider | Expected authorization and data | Proposed sync and edits | Timing and offline limits |
|---|---|---|---|
| Google Calendar | OAuth with least-privilege calendar read scope. Events, recurrence, start and reminders. | Incremental calendar sync. Later scoped event edits. Completion has no task equivalent. | Event start and alert offset differ. Cache with freshness and full resync on invalid cursor. |
| Google Tasks | OAuth with tasks read scope. Titles, notes, date and status. | Fetch lists and tasks. Later write scope for edits and status. | Treat due times as date-only pending verification. Cache last successful snapshot. |
| Todoist | Provider OAuth. Projects, tasks, status and due data. | Capability-dependent incremental sync, scoped completion and update. | Verify deadlines versus due timestamps and recurrence normalization. Cache with visible stale state. |
| Microsoft To Do | Microsoft identity OAuth with delegated task scopes. Lists, tasks, due and reminder fields. | Evaluate Graph task delta coverage and conditional updates. | Verify time-zone types and account support. Cache with visible stale state. |
| Outlook Calendar | Microsoft identity OAuth with delegated calendar scopes. Events, start, recurrence and reminder settings. | Evaluate calendar-view delta and scoped edits. No task completion. | Distinguish event time from alert offset. Cache scoped views, rebuild expired cursors. |

Default future offline mode is read-only cache. Require a separate decision on queued writes, idempotency and conflicts.

Official references for validation · [EventKit](https://developer.apple.com/documentation/eventkit), [Google Calendar](https://developers.google.com/workspace/calendar/api/guides/sync), [Google Tasks](https://developers.google.com/workspace/tasks/reference/rest), [Todoist API](https://developer.todoist.com/api/v1/), [Microsoft Graph](https://learn.microsoft.com/en-us/graph/api/overview).
