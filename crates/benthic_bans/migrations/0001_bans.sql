CREATE TABLE access_bans (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ban_type TEXT NOT NULL
        CHECK (ban_type IN ('user', 'ip', 'id0', 'grid')),
    ban_value TEXT NOT NULL COLLATE NOCASE,
    reason TEXT,
    created_by INTEGER,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at TEXT,

    UNIQUE (ban_type, ban_value)
);

CREATE INDEX idx_access_bans_lookup
    ON access_bans (ban_type, ban_value);

CREATE INDEX idx_access_bans_expiration
    ON access_bans (expires_at);
