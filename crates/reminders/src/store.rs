use crate::{
    scheduling::{next_slot, quiet, GRACE, OFFSETS},
    Action, Activity, Draft, Error, Reminder, Result, Setting, Settings, Theme, VoiceMode,
};
use rusqlite::{params, Connection, OptionalExtension, Row, Transaction, TransactionBehavior};
use std::{collections::HashMap, path::Path};

const FIELDS: &str =
    "id, revision, title, notes, due, next_at, weekdays, state, retries, follow_up, spoken, series, closed_at";

pub struct Store(Connection);

fn read(row: &Row<'_>) -> rusqlite::Result<Reminder> {
    Ok(Reminder {
        id: row.get(0)?,
        revision: row.get(1)?,
        title: row.get(2)?,
        notes: row.get(3)?,
        due: row.get(4)?,
        next_at: row.get(5)?,
        repeat: row.get(6)?,
        state: row.get(7)?,
        retries: row.get(8)?,
        follow_up: row.get(9)?,
        spoken: row.get(10)?,
        series: row.get(11)?,
        closed_at: row.get(12)?,
    })
}

fn activity(db: &Connection, kind: &str, title: &str, now: i64) -> Result<()> {
    db.execute(
        "INSERT INTO activity(at, kind, title) VALUES (?1, ?2, ?3)",
        params![now, kind, title],
    )?;
    db.execute("DELETE FROM activity WHERE at < ?1", [now - 90 * 86400])?;
    Ok(())
}

fn validate(draft: &Draft) -> Result<()> {
    if draft.title.trim().is_empty()
        || draft.title.trim().chars().count() > 120
        || draft.notes.chars().count() > 2000
        || draft.repeat > 127
        || draft.due < 0
        || draft.due > 253_402_300_799
    {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let mut db = Connection::open(path)?;
        db.busy_timeout(std::time::Duration::from_secs(2))?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        match tx.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))? {
            0 => tx.execute_batch(include_str!("../migrations/001.sql"))?,
            1 => {}
            _ => return Err(Error::Storage),
        }
        tx.commit()?;
        Ok(Self(db))
    }

    pub fn list(&self) -> Result<Vec<Reminder>> {
        let mut query = self
            .0
            .prepare(&format!("SELECT {FIELDS} FROM occurrence ORDER BY due,id"))?;
        let rows = query
            .query_map([], read)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    pub fn get(&self, id: i64) -> Result<Option<Reminder>> {
        get(&self.0, id)
    }

    pub fn activity(&self) -> Result<Vec<Activity>> {
        let mut query = self.0.prepare(
            "SELECT id, at, kind, title FROM activity ORDER BY at DESC, id DESC LIMIT 300",
        )?;
        let rows = query
            .query_map([], |r| {
                Ok(Activity {
                    id: r.get(0)?,
                    at: r.get(1)?,
                    kind: r.get(2)?,
                    title: r.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    pub fn save(
        &mut self,
        target: Option<(i64, i64)>,
        draft: Draft,
        series: bool,
        now: i64,
    ) -> Result<()> {
        validate(&draft)?;
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some((id, revision)) = target {
            let item = current(&tx, id, revision)?;
            if matches!(item.state.as_str(), "completed" | "skipped") {
                return Err(Error::InvalidInput);
            }
            let moved = item.due != draft.due;
            if moved && draft.due <= now {
                return Err(Error::InvalidInput);
            }
            if series {
                let (key, nominal) = identity(&tx, id)?;
                if moved || item.repeat != draft.repeat {
                    tx.execute(
                        "DELETE FROM occurrence WHERE series=?1 AND nominal>=?2 AND id!=?3
                         AND state IN ('scheduled','awaiting','overdue','acknowledged')",
                        params![key, nominal, id],
                    )?;
                    tx.execute(
                        "UPDATE occurrence SET anchor=CASE WHEN ?4 THEN ?2 ELSE anchor END,
                         weekdays=?3,advanced=0 WHERE id=?1",
                        params![id, draft.due, draft.repeat, moved],
                    )?;
                } else {
                    tx.execute(
                        "UPDATE occurrence SET title=?4, notes=?5, spoken=?6, follow_up=?7,
                         revision=revision+1,
                         next_at=CASE WHEN state='awaiting' AND NOT ?7 THEN NULL ELSE next_at END
                         WHERE series=?1 AND nominal>=?2 AND id!=?3
                         AND state IN ('scheduled','awaiting','overdue','acknowledged')",
                        params![
                            key,
                            nominal,
                            id,
                            draft.title.trim(),
                            draft.notes,
                            draft.spoken,
                            draft.follow_up
                        ],
                    )?;
                }
            } else if moved {
                advance(&tx, &item, now)?;
            }
            tx.execute(
                "UPDATE occurrence SET title=?2,notes=?3,due=?4,spoken=?5,follow_up=?6,
                 revision=revision+1,
                 next_at=CASE WHEN ?7 THEN ?4 WHEN state='awaiting' AND NOT ?6 THEN NULL ELSE next_at END,
                 retry_base=CASE WHEN ?7 THEN NULL ELSE retry_base END,
                 state=CASE WHEN ?7 THEN 'scheduled' ELSE state END WHERE id=?1",
                params![id, draft.title.trim(), draft.notes, draft.due, draft.spoken, draft.follow_up, moved],
            )?;
            if !moved && series && item.repeat != draft.repeat && item.state != "scheduled" {
                let current = get(&tx, id)?.ok_or(Error::Storage)?;
                advance(&tx, &current, now)?;
            }
        } else {
            if draft.due <= now {
                return Err(Error::InvalidInput);
            }
            tx.execute("INSERT INTO occurrence(nominal,anchor,title,notes,due,next_at,weekdays,spoken,follow_up)
                VALUES (?1,?1,?2,?3,?1,?1,?4,?5,?6)",
                params![draft.due,draft.title.trim(),draft.notes,draft.repeat,draft.spoken,draft.follow_up])?;
            let id = tx.last_insert_rowid();
            tx.execute("UPDATE occurrence SET series=id WHERE id=?1", [id])?;
        }
        activity(
            &tx,
            if target.is_some() {
                "Edited"
            } else {
                "Created"
            },
            draft.title.trim(),
            now,
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn act(&mut self, id: i64, revision: i64, action: Action, now: i64) -> Result<()> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let item = current(&tx, id, revision)?;
        if matches!(item.state.as_str(), "completed" | "skipped")
            && !matches!(action, Action::Undo | Action::Delete { .. })
        {
            return Err(Error::InvalidInput);
        }
        let (status, next, label) = match action {
            Action::Complete => ("completed", None, "Completed"),
            Action::Skip if item.repeat != 0 => ("skipped", None, "Skipped"),
            Action::Acknowledge if item.state == "awaiting" => {
                ("acknowledged", None, "Acknowledged")
            }
            Action::Undo
                if item.state == "completed"
                    && tx
                        .query_row(
                            "SELECT closed_at FROM occurrence WHERE id=?1",
                            [id],
                            |row| row.get::<_, Option<i64>>(0),
                        )?
                        .is_some_and(|closed| (0..=300).contains(&(now - closed))) =>
            {
                ("acknowledged", None, "Reopened")
            }
            Action::Delete { series } => {
                if series {
                    let (key, _) = identity(&tx, id)?;
                    tx.execute("DELETE FROM occurrence WHERE series=?1", [key])?;
                } else {
                    advance(&tx, &item, now)?;
                    tx.execute("DELETE FROM occurrence WHERE id=?1", [id])?;
                }
                activity(&tx, "Deleted", &item.title, now)?;
                tx.commit()?;
                return Ok(());
            }
            Action::Snooze { minutes } if (1..=1440).contains(&minutes) => {
                ("scheduled", Some(now + i64::from(minutes) * 60), "Snoozed")
            }
            Action::Reschedule { due } if due > now && due <= 253_402_300_799 => {
                ("scheduled", Some(due), "Rescheduled")
            }
            _ => return Err(Error::InvalidInput),
        };
        advance(&tx, &item, now)?;
        tx.execute(
            "UPDATE occurrence SET state=?2, next_at=?3, due=coalesce(?3,due), revision=revision+1,
            retry_base=NULL, closed_at=CASE WHEN ?2='completed' THEN ?4 ELSE NULL END WHERE id=?1",
            params![id, status, next, now],
        )?;
        activity(&tx, label, &item.title, now)?;
        tx.commit()?;
        Ok(())
    }

    pub fn delivery_allowed(&self, now: i64) -> Result<bool> {
        let settings = self.settings()?;
        Ok(settings.paused_until.is_none_or(|until| until <= now) && !quiet(&settings, now))
    }

    pub fn reconcile(&mut self, now: i64) -> Result<(Vec<Reminder>, bool)> {
        let settings = self.settings()?;
        if settings.paused_until.is_some_and(|until| until > now) || quiet(&settings, now) {
            return Ok((vec![], false));
        }
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let due = {
            let mut query = tx.prepare(&format!(
                "SELECT {FIELDS} FROM occurrence WHERE next_at<=?1 ORDER BY next_at,id"
            ))?;
            let rows = query
                .query_map([now], read)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows
        };
        let changed = !due.is_empty();
        let mut claims = Vec::new();
        for reminder in due {
            advance(&tx, &reminder, now)?;
            let deadline = reminder.next_at.ok_or(Error::Storage)?;
            let (first, base): (Option<i64>, Option<i64>) = tx.query_row(
                "SELECT first_claim,retry_base FROM occurrence WHERE id=?1",
                [reminder.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            if now.saturating_sub(deadline) > GRACE
                || base.is_some() && first.is_some_and(|at| now - at > 7200)
            {
                tx.execute("UPDATE occurrence SET state='overdue',next_at=NULL,revision=revision+1 WHERE id=?1", [reminder.id])?;
                activity(&tx, "Missed", &reminder.title, now)?;
                continue;
            }
            let offset_base = base.unwrap_or(now);
            let consumed = if base.is_some() {
                OFFSETS
                    .iter()
                    .take_while(|offset| offset_base + **offset <= now)
                    .count()
                    .max(usize::from(reminder.retries) + 1)
            } else {
                usize::from(reminder.retries)
            };
            let next = OFFSETS
                .get(consumed)
                .map(|offset| (offset_base + offset).max(now + 1))
                .filter(|at| reminder.follow_up && *at <= first.unwrap_or(now) + 7200);
            tx.execute("UPDATE occurrence SET state='awaiting', next_at=?2, retries=?3,
                revision=revision+1, first_claim=coalesce(first_claim,?4), retry_base=?5 WHERE id=?1",
                params![reminder.id, next, consumed, now, offset_base])?;
            activity(&tx, "Due", &reminder.title, now)?;
            claims.push(Reminder {
                revision: reminder.revision + 1,
                state: "awaiting".into(),
                next_at: next,
                retries: consumed as u8,
                ..reminder
            });
        }
        tx.commit()?;
        Ok((claims, changed))
    }

    pub fn wait(&self, now: i64) -> Result<u64> {
        let settings = self.settings()?;
        if let Some(until) = settings.paused_until.filter(|until| *until > now) {
            return Ok((until - now).clamp(1, 60) as u64);
        }
        if quiet(&settings, now) {
            return Ok(60);
        }
        let earliest: Option<i64> =
            self.0
                .query_row("SELECT min(next_at) FROM occurrence", [], |row| row.get(0))?;
        Ok(earliest.map_or(60, |at| (at - now).clamp(1, 60)) as u64)
    }

    pub fn settings(&self) -> Result<Settings> {
        let mut query = self.0.prepare("SELECT key,value FROM setting")?;
        let rows: HashMap<String, String> = query
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let text = |key| rows.get(key).map(String::as_str).unwrap_or_default();
        let number = |key, fallback| text(key).parse::<u16>().unwrap_or(fallback);
        Ok(Settings {
            theme: match text("theme") {
                "light" => Theme::Light,
                "dark" => Theme::Dark,
                _ => Theme::System,
            },
            mode: match text("mode") {
                "push_to_talk" => VoiceMode::PushToTalk,
                "conversation" => VoiceMode::Conversation,
                _ => VoiceMode::OutputOnly,
            },
            rate: number("rate", 100),
            voice: rows.get("voice").filter(|v| !v.is_empty()).cloned(),
            speech: text("speech") != "false",
            discreet: text("discreet") == "true",
            collapsed: text("collapsed") == "true",
            reduced_motion: text("reduced_motion") == "true",
            compact: text("compact") == "true",
            paused_until: text("pause").parse().ok(),
            quiet_start: number("quiet_start", 1320),
            quiet_end: number("quiet_end", 420),
            quiet_days: number("quiet_days", 0) as u8,
            onboarded: text("onboarded") == "true",
            snooze: number("snooze", 10),
            follow_up: text("follow_up") != "false",
        })
    }

    pub fn configure(&mut self, setting: Setting, now: i64) -> Result<()> {
        let (key, value) = match setting {
            Setting::Theme(t) => (
                "theme",
                match t {
                    Theme::System => "system",
                    Theme::Light => "light",
                    Theme::Dark => "dark",
                }
                .into(),
            ),
            Setting::Mode(m) => (
                "mode",
                match m {
                    VoiceMode::OutputOnly => "output_only",
                    VoiceMode::PushToTalk => "push_to_talk",
                    VoiceMode::Conversation => "conversation",
                }
                .into(),
            ),
            Setting::Voice(v)
                if v.as_ref().is_none_or(|s| {
                    !s.is_empty() && s.chars().count() <= 100 && !s.chars().any(char::is_control)
                }) =>
            {
                ("voice", v.unwrap_or_default())
            }
            Setting::Rate(v) if (50..=200).contains(&v) => ("rate", v.to_string()),
            Setting::Speech(v) => ("speech", v.to_string()),
            Setting::Discreet(v) => ("discreet", v.to_string()),
            Setting::Collapsed(v) => ("collapsed", v.to_string()),
            Setting::ReducedMotion(v) => ("reduced_motion", v.to_string()),
            Setting::Compact(v) => ("compact", v.to_string()),
            Setting::Onboarded(v) => ("onboarded", v.to_string()),
            Setting::FollowUp(v) => ("follow_up", v.to_string()),
            Setting::Pause(v) if v.is_none_or(|at| at > now) => {
                ("pause", v.map(|at| at.to_string()).unwrap_or_default())
            }
            Setting::QuietStart(v) if v < 1440 => ("quiet_start", v.to_string()),
            Setting::QuietEnd(v) if v < 1440 => ("quiet_end", v.to_string()),
            Setting::QuietDays(v) if v < 128 => ("quiet_days", v.to_string()),
            Setting::Snooze(v) if (1..=1440).contains(&v) => ("snooze", v.to_string()),
            _ => return Err(Error::InvalidInput),
        };
        self.0.execute("INSERT INTO setting(key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![key,value])?;
        Ok(())
    }

    pub fn clear(&mut self) -> Result<()> {
        let tx = self.0.transaction()?;
        tx.execute_batch("DELETE FROM occurrence; DELETE FROM activity; DELETE FROM setting;")?;
        tx.commit()?;
        Ok(())
    }
}

fn get(db: &Connection, id: i64) -> Result<Option<Reminder>> {
    Ok(db
        .query_row(
            &format!("SELECT {FIELDS} FROM occurrence WHERE id=?1"),
            [id],
            read,
        )
        .optional()?)
}

fn current(db: &Connection, id: i64, revision: i64) -> Result<Reminder> {
    get(db, id)?
        .filter(|item| item.revision == revision)
        .ok_or(Error::StaleRevision)
}

fn identity(db: &Connection, id: i64) -> Result<(i64, i64)> {
    Ok(db.query_row(
        "SELECT series,nominal FROM occurrence WHERE id=?1",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?)
}

fn advance(tx: &Transaction<'_>, item: &Reminder, now: i64) -> Result<()> {
    let (series, nominal, anchor, advanced): (i64, i64, i64, bool) = tx.query_row(
        "SELECT series,nominal,anchor,advanced FROM occurrence WHERE id=?1",
        [item.id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )?;
    if !advanced {
        if let Some(due) = next_slot(item.repeat, anchor, nominal.max(now)) {
            tx.execute("INSERT INTO occurrence(series,nominal,anchor,title,notes,due,next_at,weekdays,spoken,follow_up)
                VALUES (?1,?2,?3,?4,?5,?2,?2,?6,?7,?8) ON CONFLICT(series,nominal) DO NOTHING",
                params![series,due,anchor,item.title,item.notes,item.repeat,item.spoken,item.follow_up])?;
        }
        tx.execute("UPDATE occurrence SET advanced=1 WHERE id=?1", [item.id])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(due: i64, repeat: u8) -> Draft {
        Draft {
            title: "Check reminders".into(),
            notes: String::new(),
            due,
            repeat,
            spoken: true,
            follow_up: true,
        }
    }

    #[test]
    fn claimed_work_survives_restart_without_duplicate_delivery() {
        let path =
            std::env::temp_dir().join(format!("brahm-production-{}.sqlite", std::process::id()));
        let at = 1_800_000_000;
        {
            let mut store = Store::open(&path).unwrap();
            store.save(None, draft(at, 0), false, at - 30).unwrap();
            assert!(store.reconcile(at - 1).unwrap().0.is_empty());
            assert_eq!(store.reconcile(at).unwrap().0.len(), 1);
        }
        {
            let mut store = Store::open(&path).unwrap();
            assert!(store.reconcile(at).unwrap().0.is_empty());
            let item = store.list().unwrap().pop().unwrap();
            store
                .act(
                    item.id,
                    item.revision,
                    Action::Snooze { minutes: 30 },
                    at + 1,
                )
                .unwrap();
            assert_eq!(
                store.act(item.id, item.revision, Action::Complete, at + 1),
                Err(Error::StaleRevision)
            );
        }
        let store = Store::open(&path).unwrap();
        assert_eq!(store.list().unwrap()[0].due, at + 1801);
        drop(store);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn occurrence_skip_and_move_preserve_future_series() {
        let mut store = Store::open(":memory:").unwrap();
        let due = 1_800_000_000;
        store.save(None, draft(due, 127), false, due - 60).unwrap();
        let item = store.list().unwrap().pop().unwrap();
        store
            .act(item.id, item.revision, Action::Skip, due - 2)
            .unwrap();
        let items = store.list().unwrap();
        let future = items.iter().find(|r| r.state == "scheduled").unwrap();
        assert_eq!(future.series, item.series);
        assert!(future.due > due);
        assert_eq!(items.iter().filter(|r| r.state == "skipped").count(), 1);
        let nominal = future.due;
        store
            .act(
                future.id,
                future.revision,
                Action::Reschedule {
                    due: nominal + 1800,
                },
                due,
            )
            .unwrap();
        let items = store.list().unwrap();
        assert_eq!(
            items.iter().find(|r| r.id == future.id).unwrap().due,
            nominal + 1800
        );
        assert!(items
            .iter()
            .any(|r| r.id != item.id && r.id != future.id && r.due > nominal + 1800));
    }

    #[test]
    fn invokes_only_three_followups_and_defers_while_paused() {
        let mut store = Store::open(":memory:").unwrap();
        let due = 1_800_000_000;
        store.save(None, draft(due, 0), false, due - 60).unwrap();
        store
            .configure(Setting::Pause(Some(due + 20)), due - 1)
            .unwrap();
        assert!(store.reconcile(due).unwrap().0.is_empty());
        let delivery = due + 20;
        for (retries, offset) in [0, 300, 900, 1800].into_iter().enumerate() {
            let claims = store.reconcile(delivery + offset).unwrap().0;
            assert_eq!(claims[0].retries, retries as u8);
            assert!(store.reconcile(delivery + offset).unwrap().0.is_empty());
        }
        assert_eq!(store.list().unwrap()[0].next_at, None);
    }

    #[test]
    fn editing_metadata_does_not_restart_an_awaiting_deadline() {
        let due = 1_800_000_000;
        let mut store = Store::open(":memory:").unwrap();
        store.save(None, draft(due, 0), false, due - 1).unwrap();
        let item = store.reconcile(due).unwrap().0.pop().unwrap();
        let mut edit = draft(due, 0);
        edit.title = "Updated title".into();
        store
            .save(Some((item.id, item.revision)), edit, false, due + 10)
            .unwrap();
        let saved = store.get(item.id).unwrap().unwrap();
        assert_eq!(saved.title, "Updated title");
        assert_eq!(saved.next_at, item.next_at);
        assert_eq!(saved.state, "awaiting");
    }

    #[test]
    fn simultaneous_connections_reconcile_each_revision_once() {
        let db =
            std::env::temp_dir().join(format!("brahm-claim-race-{}.sqlite", std::process::id()));
        let due = 1_800_000_000;
        Store::open(&db)
            .unwrap()
            .save(None, draft(due, 0), false, due - 1)
            .unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let handles: Vec<_> = (0..2)
            .map(|_| {
                let path = db.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    let mut store = Store::open(path).unwrap();
                    barrier.wait();
                    store.reconcile(due).unwrap().0.len()
                })
            })
            .collect();
        assert_eq!(
            handles
                .into_iter()
                .map(|h| h.join().unwrap())
                .sum::<usize>(),
            1
        );
        std::fs::remove_file(db).unwrap();
    }
}
