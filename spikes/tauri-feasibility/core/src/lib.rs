pub mod voice;

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const RETRIES: [i64; 3] = [300, 900, 1800];
const CATCH_UP: i64 = 1800;
const SELECT: &str =
    "SELECT id, title, due, next_at, revision, retries, anchor, coalesce(disposition, state) FROM reminder";

pub trait Clock {
    fn now(&self) -> i64;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Error {
    Storage,
    InvalidInput,
    StaleRevision,
}

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Serialize)]
pub struct Reminder {
    pub id: i64,
    pub title: String,
    pub due: i64,
    pub next_at: Option<i64>,
    pub revision: i64,
    pub retries: usize,
    pub anchor: Option<i64>,
    pub state: String,
}

fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Reminder> {
    Ok(Reminder {
        id: row.get(0)?,
        title: row.get(1)?,
        due: row.get(2)?,
        next_at: row.get(3)?,
        revision: row.get(4)?,
        retries: row.get(5)?,
        anchor: row.get(6)?,
        state: row.get(7)?,
    })
}

pub struct Store<C> {
    db: Connection,
    clock: C,
}

impl<C: Clock> Store<C> {
    pub fn open(path: impl AsRef<Path>, clock: C) -> Result<Self> {
        let mut db = Connection::open(path)?;
        db.pragma_update(None, "foreign_keys", true)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        match version {
            0 => {
                tx.execute_batch(include_str!("migration.sql"))?;
                tx.execute_batch(include_str!("migration-2.sql"))?;
            }
            1 => tx.execute_batch(include_str!("migration-2.sql"))?,
            2 => {}
            _ => return Err(Error::Storage),
        }
        tx.commit()?;
        Ok(Self { db, clock })
    }

    pub fn create(&mut self, title: &str, delay_seconds: i64) -> Result<i64> {
        let title = title.trim();
        if title.is_empty() || title.chars().count() > 120 || !(1..=86400).contains(&delay_seconds)
        {
            return Err(Error::InvalidInput);
        }
        let due = self.clock.now().saturating_add(delay_seconds);
        self.db.execute(
            "INSERT INTO reminder (title, due, next_at) VALUES (?1, ?2, ?2)",
            params![title, due],
        )?;
        Ok(self.db.last_insert_rowid())
    }

    pub fn list(&self) -> Result<Vec<Reminder>> {
        let mut query = self.db.prepare(&format!("{SELECT} ORDER BY due, id"))?;
        let rows = query
            .query_map([], read)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn complete(&mut self, id: i64, revision: i64) -> Result<()> {
        self.update(
            "UPDATE reminder SET state='completed', disposition=NULL, next_at=NULL, revision=revision+1
             WHERE id=?1 AND revision=?2 AND state!='completed'",
            params![id, revision],
        )
    }

    pub fn snooze(&mut self, id: i64, revision: i64) -> Result<()> {
        self.postpone(id, revision, 10)
    }

    pub fn postpone(&mut self, id: i64, revision: i64, minutes: u16) -> Result<()> {
        if !(1..=1440).contains(&minutes) {
            return Err(Error::InvalidInput);
        }
        let due = self.clock.now().saturating_add(i64::from(minutes) * 60);
        self.update(
            "UPDATE reminder SET due=?3, next_at=?3, anchor=NULL, state='scheduled', disposition=NULL, revision=revision+1
             WHERE id=?1 AND revision=?2 AND state!='completed'",
            params![id, revision, due],
        )
    }

    pub fn skip(&mut self, id: i64, revision: i64) -> Result<()> {
        self.update(
            "UPDATE reminder SET state='completed', disposition='skipped',
             next_at=NULL, revision=revision+1 WHERE id=?1 AND revision=?2 AND state='awaiting'",
            params![id, revision],
        )
    }

    pub fn acknowledge(&mut self, id: i64, revision: i64) -> Result<()> {
        self.update(
            "UPDATE reminder SET next_at=NULL, disposition='acknowledged', revision=revision+1
             WHERE id=?1 AND revision=?2 AND state='awaiting'",
            params![id, revision],
        )
    }

    fn update(&mut self, sql: &str, args: impl rusqlite::Params) -> Result<()> {
        if self.db.execute(sql, args)? == 0 {
            return Err(Error::StaleRevision);
        }
        Ok(())
    }

    pub fn next_wait_seconds(&self) -> Result<u64> {
        let next: Option<i64> =
            self.db
                .query_row("SELECT min(next_at) FROM reminder", [], |row| row.get(0))?;
        let wait = next.map_or(60, |at| at.saturating_sub(self.clock.now()).clamp(0, 60));
        Ok(wait as u64)
    }

    // Return only newly committed claims. A reopened process never replays a claim.
    pub fn reconcile(&mut self) -> Result<Vec<Reminder>> {
        let now = self.clock.now();
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let due = {
            let mut query = tx.prepare(&format!(
                "{SELECT} WHERE next_at <= ?1 ORDER BY next_at, id"
            ))?;
            let rows = query
                .query_map([now], read)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows
        };
        let mut claimed = Vec::new();
        for reminder in due {
            let deadline = reminder.next_at.ok_or(Error::Storage)?;
            if now.saturating_sub(deadline) > CATCH_UP
                || reminder
                    .anchor
                    .is_some_and(|anchor| now > anchor.saturating_add(CATCH_UP))
            {
                tx.execute(
                    "UPDATE reminder SET state='overdue', next_at=NULL, revision=revision+1 WHERE id=?1",
                    [reminder.id],
                )?;
                continue;
            }
            let anchor = reminder.anchor.unwrap_or(now);
            let retries = if reminder.anchor.is_some() {
                RETRIES
                    .iter()
                    .take_while(|offset| anchor.saturating_add(**offset) <= now)
                    .count()
                    .max(reminder.retries + 1)
            } else {
                reminder.retries
            };
            let next = RETRIES
                .get(retries)
                .map(|offset| anchor.saturating_add(*offset));
            let revision = reminder.revision + 1;
            tx.execute(
                "INSERT INTO attempt (reminder_id, revision, claimed_at) VALUES (?1, ?2, ?3)",
                params![reminder.id, revision, now],
            )?;
            tx.execute(
                "UPDATE reminder SET state='awaiting', next_at=?2, anchor=?3, retries=?4, revision=?5 WHERE id=?1",
                params![reminder.id, next, anchor, retries, revision],
            )?;
            claimed.push(Reminder {
                state: "awaiting".into(),
                revision,
                anchor: Some(anchor),
                retries,
                next_at: next,
                ..reminder
            });
        }
        tx.commit()?;
        Ok(claimed)
    }

    pub fn awaiting(&self, id: i64, revision: i64) -> Result<Option<Reminder>> {
        Ok(self
            .db
            .query_row(
                &format!("{SELECT} WHERE id=?1 AND revision=?2 AND state='awaiting'"),
                params![id, revision],
                read,
            )
            .optional()?)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SpeechStatus {
    Idle,
    Speaking,
    Unavailable,
}

pub struct Voice {
    pub id: String,
    pub language: String,
}

pub struct Utterance<'a> {
    pub text: &'a str,
    pub voice: Option<&'a str>,
    pub rate: f32,
    pub volume: f32,
}

pub trait SpeechService {
    type Error;
    fn voices(&self) -> std::result::Result<Vec<Voice>, Self::Error>;
    fn speak(&mut self, utterance: Utterance<'_>) -> std::result::Result<(), Self::Error>;
    fn cancel(&mut self) -> std::result::Result<(), Self::Error>;
    fn status(&self) -> SpeechStatus;
}

#[cfg(test)]
mod tests;
