# Information architecture

The primary window opens to Today. Sidebar destinations are Today, Upcoming, All Reminders, Completed, Integrations and Activity. Settings is accessible from the application menu, sidebar and tray or menu bar where available.

| Surface | Content order | Relationships |
|---|---|---|
| Today | Date, Overdue, Upcoming today, Completed today | Rows open occurrence detail. New opens the editor. |
| Upcoming | Tomorrow, This week, Later, sorted by effective time | Rows open occurrence detail with scope-aware editing |
| All Reminders | Search and filters, definitions grouped by list | Definition opens series detail and its upcoming occurrences |
| Completed | Recent completions, grouped by date | Detail links to the series and activity |
| Integrations | Available provider status, list choices, sync result and controls | Selected lists surface in the All Reminders source filter |
| Activity | Time, event, source, reminder | Filter by reminder or event, open detail if still available |
| Tray or menu bar | Status, next reminders, overdue count, quick actions | Open app, settings or active panel |
| Floating panel | Title, schedule, source, status and actions | Snooze menu and reschedule sheet remain subordinate to the current occurrence |
| Onboarding | Introduction, voice, optional connection, preferences, test | Resume interrupted steps. Finish opens Today. |

A future command bar creates an editable draft or selects a specific occurrence. It reuses existing editor and confirmation paths.
