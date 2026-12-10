CREATE TABLE user_log (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    user_name   TEXT,
    user_id     TEXT,
    ip          TEXT,
    id0         TEXT,
    grid        TEXT,
    first_visit TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_visit  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    visit_count INTEGER NOT NULL DEFAULT 1,
    created_at  TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
)
