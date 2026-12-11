CREATE TABLE reminder (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL CHECK(length(title) BETWEEN 1 AND 120),
    due INTEGER NOT NULL,
    next_at INTEGER,
    revision INTEGER NOT NULL DEFAULT 0 CHECK(revision >= 0),
    retries INTEGER NOT NULL DEFAULT 0 CHECK(retries BETWEEN 0 AND 3),
    anchor INTEGER,
    state TEXT NOT NULL DEFAULT 'scheduled'
      CHECK(state IN ('scheduled', 'awaiting', 'completed', 'overdue')),
    CHECK(state != 'completed' OR next_at IS NULL)
);
CREATE INDEX reminder_deadline ON reminder(next_at, id) WHERE next_at IS NOT NULL;
CREATE TABLE attempt (
    reminder_id INTEGER NOT NULL REFERENCES reminder(id) ON DELETE CASCADE,
    revision INTEGER NOT NULL,
    claimed_at INTEGER NOT NULL,
    PRIMARY KEY(reminder_id, revision)
);
PRAGMA user_version = 1;
