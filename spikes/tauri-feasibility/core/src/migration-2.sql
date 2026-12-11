ALTER TABLE reminder ADD COLUMN disposition TEXT CHECK(disposition IN ('skipped', 'acknowledged'));
PRAGMA user_version = 2;
