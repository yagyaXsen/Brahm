# Reminder engine

## Scheduling and calendar rules

On launch, wake, clock or time-zone change, or committed mutation, reconcile due work and arm one cancellable timer for the next eligible deadline. Future providers also reconcile on permission or source changes. Use wall time for persisted deadlines and a monotonic wait while awake. Re-read wall time when the timer fires. Engine state stays available with the main window closed. Sleep, shutdown and Quit suspend in-process delivery.

Anchor native recurrence to wall time in the saved IANA zone. Travel changes displayed local time and quiet-hour evaluation, while series slots retain their saved zone. Snooze uses an elapsed interval from the action instant. Spring gaps use the first valid instant after the gap, with the adjusted time shown. Fall overlaps choose the earlier instant. Key slots by nominal calendar components and rule generation. For a series edit, invalidate affected future slots atomically. Skip past weeks without replaying every historical slot. If an older slot is snoozed, maintain it independently of the next slot. Persist the next eligible slot for each definition and expand using bounded queries.

## States

Due and delivering describe eligibility and attempt progress. Persist attempt status separately. Definition lifecycle is active or archived.

```mermaid
stateDiagram-v2
  [*] --> Scheduled
  Scheduled --> Awaiting: present
  Scheduled --> Missed: grace expires
  Awaiting --> Acknowledged: acknowledge
  Awaiting --> Awaiting: retry or dismiss
  Scheduled --> Snoozed: snooze
  Awaiting --> Snoozed: snooze
  Acknowledged --> Snoozed: snooze
  Snoozed --> Awaiting: present
  Snoozed --> Missed: grace expires
  Awaiting --> Completed: done
  Acknowledged --> Completed: done
  Completed --> Acknowledged: eligible local undo
  Awaiting --> Skipped: skip
  Scheduled --> Cancelled: invalidate
  Acknowledged --> InProgress: P1 start
  InProgress --> Completed: done
```

The transition table includes actions exposed from list views as well as the panel.

| Trigger | Valid source and result | Effect |
|---|---|---|
| Present initial or snoozed delivery | Scheduled or Snoozed → Awaiting | Record presentation, calculate next permitted retry |
| Follow-up | Awaiting, or Acknowledged with explicit override → same state | Consume one remaining retry on presentation or uncertain crash claim |
| Panel close/ignore | Awaiting or Acknowledged → same | Hide panel on Close, preserve eligibility |
| Acknowledge | Awaiting → Acknowledged | Default cancels retries |
| Snooze or occurrence reschedule | Scheduled, Awaiting, Acknowledged, Snoozed or Missed → Snoozed or Scheduled | Persist new effective deadline, invalidate old output. Reset retry offsets on next presentation while keeping consumed automatic retry count for the occurrence. |
| Done or series occurrence Skip | Any nonfinal state, or Missed → Completed or Skipped | Clear next deadline, cancel speech and panel. Skip requires recurrence. |
| Delete, disconnect or invalidate | Any nonfinal state → Cancelled | Stop all pending work. Retain history as policy allows. |
| Grace expires | Scheduled or Snoozed → Missed | Keep visible with explicit actions, clear automatic delivery |
| Start in P1 | Acknowledged or Awaiting → InProgress after successful open | Stop retries. Open failure leaves previous state. |
| Undo | Eligible local Completed → Acknowledged | Revision check and short UI undo window. No automatic retries. |

Missed is terminal for automatic delivery. Completed, Skipped and Cancelled reject stale delivery and changes except the explicit Undo path. Reject invalid input and stale revisions without mutation.

## Retry and recovery policy

Persistent is the default, with retries at 5, 15 and 30 minutes after the initial delivery. The limit is three automatic retries. A two-hour retry window from the first presentation remains a proposal. Snooze is an explicit new delivery, with no new automatic budget. A rescheduled or snoozed presentation uses its new base for retry offsets while retaining the hard expiry from the first presentation. Expired retries are dropped. No response after the final attempt leaves an overdue actionable item.

Proposed catch-up grace is 30 minutes after an initial or snoozed due time. Quiet hours and pause suppress delivery without consuming retries. Reevaluate on resume. Suppressed initial deliveries outside grace become missed, including while paused indefinitely. Drop elapsed retries if outside expiry and coalesce multiple elapsed retry deadlines into at most one eligible follow-up. Pause overrides priority. Quiet hours use device-local weekday and overnight intervals, with explicitly opted-in high-priority exceptions.

Order delivery by priority, effective deadline and stable ID. Serialize speech. Limit automatic catch-up speech to one item per reconciliation backlog and group other eligible items visually. Revalidate revision and policy before presenting and before speaking. Future integrations also check source freshness. Cancel pending speech on terminal action, active edit or newly applicable suppression.

Persist each unique claim before presentation and use revision-checked transitions. Recovery treats interrupted claims as uncertain, consumes the attempt conservatively, surfaces the reminder visually and avoids replaying speech for that claim. Presentation and database commit cannot be atomic across OS APIs. Prefer duplicate avoidance and log the uncertainty. Use stable identifiers for optional visual notifications, cancel stale requests and avoid dual alerts for the same local attempt. OS notification behavior during app termination requires validation. P0 relies on in-app scheduling and wake/launch reconciliation.

## Desktop runtime contract

The Rust scheduler is owned by the desktop process. The React window subscribes to snapshots and never advances reminders itself. A single driver wakes at the next durable deadline, on mutation, or on a supported lifecycle notification. A low-frequency wall-clock reconciliation ceiling covers missing wake or clock-change signals without busy polling. Database transactions serialize claim creation and deadline advancement. Recheck attempt revision before a queued delivery is played, and cancel queued work when completion or snooze invalidates it. A missing tray leaves an explicit visible control path. Explicit Quit stops in-process delivery.
