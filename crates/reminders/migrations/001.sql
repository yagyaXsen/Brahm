CREATE TABLE occurrence (
  id INTEGER PRIMARY KEY,
  series INTEGER,
  nominal INTEGER NOT NULL,
  anchor INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 0,
  title TEXT NOT NULL CHECK (length(title) BETWEEN 1 AND 120),
  notes TEXT NOT NULL CHECK (length(notes) <= 2000),
  due INTEGER NOT NULL,
  next_at INTEGER,
  weekdays INTEGER NOT NULL CHECK (weekdays BETWEEN 0 AND 127),
  state TEXT NOT NULL DEFAULT 'scheduled' CHECK (state IN
    ('scheduled', 'awaiting', 'completed', 'skipped', 'overdue', 'acknowledged')),
  retries INTEGER NOT NULL DEFAULT 0 CHECK (retries BETWEEN 0 AND 3),
  first_claim INTEGER,
  retry_base INTEGER,
  closed_at INTEGER,
  advanced INTEGER NOT NULL DEFAULT 0,
  spoken INTEGER NOT NULL,
  follow_up INTEGER NOT NULL,
  UNIQUE(series, nominal)
);
CREATE INDEX deadline ON occurrence(next_at) WHERE next_at IS NOT NULL;
CREATE TABLE activity (
  id INTEGER PRIMARY KEY,
  at INTEGER NOT NULL,
  kind TEXT NOT NULL,
  title TEXT NOT NULL
);
CREATE TABLE setting (key TEXT PRIMARY KEY, value TEXT NOT NULL);
PRAGMA user_version = 1;
