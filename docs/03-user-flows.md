# User flows

## 1. First use

```mermaid
flowchart TD
  A[Intro and voice preview] --> B[Choose voice interaction and permissions if needed]
  B --> C[Choose reminders preferences and quiet hours]
  C --> D[Try sample with Done or Snooze]
  D -->|Skip or finish| E[Today]
  D -->|Speech unavailable| F[Visual sample] --> E
  C -->|Exit| G[Resume saved onboarding later]
```

## 2. Native creation

```mermaid
flowchart TD
  A[New reminder] --> B[Title date time and optional rule]
  B -->|Cancel| C[Return to origin]
  B --> D{Validate and save}
  D -->|Invalid or store error| B
  D -->|Saved| E[Create next slot and arm scheduler]
  E --> F[Due delivery]
```

## 3. Future Apple Reminders connection on macOS

```mermaid
flowchart TD
  A[Connect] --> B{Authorization}
  B -->|Denied or cancelled| C[Continue with local reminders]
  B -->|Granted| D[Select lists and enable voice]
  D --> E{Fetch and reconcile}
  E -->|Failed| F[Show retry and keep connection status]
  E -->|Success| G[Upsert and schedule supported items once]
  G --> H[Show unsupported items with reason]
```

## 4. Due delivery

```mermaid
flowchart TD
  A[Due occurrence] --> B{Active and policy allows?}
  B -->|Stale| C[Drop delivery]
  B -->|Suppressed| D[Defer or mark missed]
  B -->|Allowed| E[Present panel and queue speech if enabled]
  E -->|Speech unavailable| F[Keep visual actions]
  E --> G[Await response]
  F --> G
  G -->|Close| H[Hide only]
  G -->|Action| I[Commit validated transition]
  I -->|Stale or failed| J[Refresh state or offer retry]
```

## 5. Ignored reminder

```mermaid
flowchart TD
  A[Presented with no response or dismissed] --> B{Retry eligible?}
  B -->|Yes| C[Persist next retry deadline]
  C --> D{Still eligible when claimed?}
  D -->|Yes| E[Present next attempt] --> B
  D -->|No| F[Cancel or defer per policy]
  B -->|No| G[Keep occurrence visible without automatic prompts]
  C -->|Acknowledged or done| H[Cancel pending retries under applicable policy]
```

## 6. Busy user

```mermaid
flowchart TD
  A[Select Snooze or use a voice command] --> B{Resolve duration}
  B -->|Cancel| C[Keep current schedule]
  B -->|Ambiguous or invalid| D[Offer presets or ask for time] --> B
  B -->|Valid| E[Persist effective time and cancel old attempt]
  E -->|Store error| F[Keep prior state and show Retry]
  E -->|Saved| G[Deliver later if eligible]
```

## 7. Completion

```mermaid
flowchart TD
  A[Select Done or Done on this Mac] --> B{Commit against current revision}
  B -->|Error or stale| C[Retain or refresh UI with explanation]
  B -->|Valid| D[Persist completion and cancel pending work]
  D --> E[Update Today and Activity]
  E -->|Eligible local Undo| F[Return to acknowledged]
  D -->|Future authorized write support| G[Show pending source result or retry]
```

## 8. Recurring occurrence

```mermaid
flowchart TD
  A[Series rule] --> B[Generate next stable slot]
  B --> C[Deliver when due]
  C -->|Complete or skip| D[Finalize current slot]
  C -->|Reschedule this occurrence| E[Keep slot key and change delivery time]
  D --> F[Keep future series slots]
  C -->|Cancel edit| G[Keep current schedule]
  B -->|Invalid imported rule| H[Show unsupported timing]
```

## 9. Restart or wake

```mermaid
flowchart TD
  A[Launch or wake] --> B{Open and reconcile store}
  B -->|Failure| C[Pause delivery and offer retry]
  B -->|Ready| D{Within grace and eligible?}
  D -->|Yes| E[Queue bounded catch-up]
  D -->|No and initial overdue| F[Record missed]
  D -->|Already claimed| G[Recover without repeating speech]
  E --> H[Rearm next deadline]
  F --> H
  G --> H
```

## 10. Future external conflict

```mermaid
flowchart TD
  A[Store change or refresh] --> B{Authoritative snapshot?}
  B -->|No| C[Keep mappings and suspend affected deliveries if stale]
  B -->|Yes| D{Source change}
  D -->|Complete or delete| E[Stop associated delivery]
  D -->|Due time or rule changed| F[Clear obsolete snooze and reconcile]
  D -->|Metadata only| G[Retain snooze]
  E --> H[Refresh UI and activity]
  F --> H
  G --> H
```

## 11. Standalone voice response

```mermaid
flowchart TD
  A[Push to talk or opt-in reply after playback] --> B{Permission and speech stopped?}
  B -->|Denied or unavailable| C[Use text or buttons]
  B -->|Ready| D[Capture short utterance]
  D -->|Cancel or fail| C
  D -->|Transcript| E[Validate typed intent against current item]
  E -->|Ambiguous| F[Clarify or cancel]
  E -->|Valid| G[Preview and confirm when required]
  G -->|Confirmed| H[Execute and show result]
  G -->|Dismissed| C
```

## 12. Pause and quiet hours

```mermaid
flowchart TD
  A[Pause or enter quiet hours] --> B[Stop new delivery claims]
  B --> C[Preserve pending items and stop suppressed output]
  C --> D{Resume or allowed time?}
  D -->|Still paused| C
  D -->|Yes| E{Eligible within policy?}
  E -->|Yes| F[Present bounded catch-up]
  E -->|No| G[Keep visible and record missed if applicable]
```
