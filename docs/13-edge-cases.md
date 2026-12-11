# Edge cases and recovery

| Scenario | Expected behavior and recovery | Acceptance |
|---|---|---|
| Sleep | Reconcile on wake using grace window and grouped backlog. | No speech during sleep and one eligible catch-up speech at most. |
| Shutdown | Reconcile after the app launches again. | Older due items show Missed and current ones use normal grace. |
| Tray unavailable | Keep the main window available and explain process lifetime. | Closing the only usable surface does not leave an inaccessible background process. |
| App quit | In-process delivery stops. Respect actual login registration. | Relaunch restores persisted schedule. |
| Restart during speech | Recover uncertain committed attempt without replay. | Same claim yields at most one speech start across restart. |
| Offline | Deliver local reminders using available system voices. | Create, deliver, snooze and complete with networking disabled. |
| Muted output or absent voice | Keep visual actions and expose missing voice status where detectable. | Done and Snooze work without audio. |
| Simultaneous reminders | Stable priority ordering and one speech channel. | No overlap and pending items remain accessible. |
| Quiet hours or pause | Suppress, cancel suppressed output and reconcile at allowed time. | Pause overrides priority and suppressed attempts preserve retry budget. |
| Delete during delivery | Commit cancellation and invalidate queued/current speech. | Callback cannot restore or schedule the item. |
| External completion or deletion · post-MVP provider | Reconcile confirmed change and cancel local snooze and retries. | No new delivery after reconciliation. |
| Permission revoked · post-MVP provider | Suspend provider delivery, retain local data controls. | No cached imported item speaks after revocation detection. |
| Microphone denied | Offer text and buttons. | No audio capture occurs. |
| Incorrect transcript | Show editable text and confirm consequential changes. | Cancel leaves state unchanged. |
| Invalid AI output | Reject and preserve draft. | No command reaches persistence. |
| Integration unavailable · post-MVP provider | Show freshness and retry. Keep mappings when fetch is incomplete. | Failed refresh causes no mass deletion. |
| Duplicate snapshots or ID churn · post-MVP provider | Stable upsert, conservative identity reconciliation. | Replays do not create new attempts and ambiguous items remain silent. |
| No precise external time · post-MVP provider | Show eligibility reason. | No generated due time. |
| External recurrence changes · post-MVP provider | Invalidate obsolete slot and reconcile next supported slot. | Old callbacks and snoozes cannot fire. |
| Clock jumps | Recompute deadlines after signal and timer wake. | Backward change cannot repeat an emitted claim. |
| Travel | Display device-local time, schedule in stored zone, reevaluate quiet hours locally. | Same native slot identity across travel. |
| DST gap or overlap | Use first valid instant after gap or earlier overlap. | Exactly one stable slot with expected time. |
| Panel closed | Hide, keep pending action and eligible follow-ups. | Remains visible in Today and no completion is recorded. |
| Rapid conflicting actions | Compare revisions through one writer. | Exactly one same-revision mutation commits. |
| Migration fails | Preserve original data and pause delivery. Offer retry or supported recovery. | No destructive reset or phantom delivery. |
| Storage unavailable | Block mutations and new claims, keep an error state. | No acknowledged save or unclaimed delivery. |
| P1 shortcut fails | Report failure and allow retry without state change. | No completion or duplicate open from automatic retry. |
