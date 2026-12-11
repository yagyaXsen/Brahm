# Local data model

Use UUID primary keys unless specified. Dates are UTC instants unless represented as calendar components. Store enum values with a versioned encoding. Store relationships by required IDs where applicable.

```mermaid
erDiagram
  REMINDER_DEFINITION ||--o{ REMINDER_OCCURRENCE : generates
  REMINDER_DEFINITION ||--o| RECURRENCE_RULE : embeds
  REMINDER_DEFINITION ||--o| FOLLOW_UP_POLICY : overrides
  USER_PREFERENCES ||--|| FOLLOW_UP_POLICY : defaults
  REMINDER_OCCURRENCE ||--o{ DELIVERY_ATTEMPT : claims
  INTEGRATION_CONNECTION ||--o{ EXTERNAL_MAPPING : owns
  REMINDER_DEFINITION ||--o| EXTERNAL_MAPPING : mirrors
  REMINDER_OCCURRENCE o|--o{ ACTIVITY_EVENT : records
```

| Entity | Fields beyond primary key | Constraints and lifecycle |
|---|---|---|
| ReminderDefinition | title String, notes String?, anchor DateComponents, zoneID String, priority enum, category String?, mode enum, source enum, actionURL URL? reserved for P1, created/modified Date, revision Int, archivedAt Date? | Nonblank title, valid anchor and zone. Archive on delete and cancel active work. Purge according to retention. |
| RecurrenceRule | frequency enum, interval Int, weekdays Set of weekday, optional end DateComponents | Embedded value on definition. Positive interval, nonempty weekday set for selected weekdays. P0 editor uses interval 1. |
| ReminderOccurrence | definitionID UUID, slotKey String, originalDue Date, effectiveDue Date, nextAttemptAt Date?, state enum, revision Int, scheduleGeneration Int, completedAt Date?, firstPresentedAt Date?, expiryAt Date?, terminalReason enum? | Unique definition + stable slot key. Terminal states clear eligibility. Persist snooze and reschedule separately from nominal slot. |
| DeliveryAttempt | occurrenceID UUID, generation Int, ordinal Int, kind enum, claimedAt Date, presentedAt Date?, finishedAt Date?, status enum, speechOutcome enum? | Unique occurrence + generation + ordinal. Insert claim before output and retain through crash recovery. |
| FollowUpPolicy | enabled Bool, offsets array of durations, maxRetries Int, maxDuration duration, speakRetries Bool, stopOnAcknowledged Bool | Embedded global or per-definition override. Strictly increasing positive offsets within duration, bounded by engine caps. |
| ExternalReminderMapping | connectionID UUID, definitionID UUID, providerItemID String, externalID String?, listID String, timing fingerprint String, lastSeen Date, syncStatus enum | Unique connection + provider item ID and at most one mapping per definition. External ID is a recovery hint. Retain minimal deduplication marker where feasible and safe. |
| IntegrationConnection | provider enum, status enum, selected list IDs and voice flags, lastSuccess Date?, lastErrorCode enum? | One Apple connection per local app profile. Disconnect detaches mappings and removes cached content per integration policy. |
| UserPreferences | singleton key, voice ID/language/name/tone/rate/volume, voiceEnabled Bool, defaultMode enum, snooze duration, quiet intervals and days, priority exception Bool, pause state, login desired Bool, privacy style enum | Persist preferences separately from actual system authorization and registration state. |
| ActivityEvent | timestamp Date, kind enum, occurrenceID UUID?, source enum, reason enum? | Append with transition where possible. No raw transcripts or payloads. Expire by retention or clear on data deletion. |

Use explicit unique keys or adapter-enforced composite keys with single-writer checks backed by storage constraints where available. Persist deadlines, attempt claims, revisions and source fingerprints. Derive dashboard groups, overdue status, next timer and display strings. Index deadline and history fetches as supported and validate query costs. Use versioned schemas and migration fixtures. Migration failure preserves the store and disables delivery until recovery. Explicit data deletion first cancels pending work. Future provider tokens belong in Keychain.
