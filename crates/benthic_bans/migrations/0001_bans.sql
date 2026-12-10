CREATE TABLE access_bans (
    id INTEGER PRIMARY KEY,
    ban_type TEXT NOT NULL
        CHECK (ban_type IN (
            'user',
            'ip',
            'id0',
            'grid'
        )),
    ban_value TEXT NOT NULL COLLATE NOCASE,
    reason TEXT,
    created_by INTEGER,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at TEXT,
    CHECK (expires_at IS NULL OR expires_at > created_at),
    UNIQUE (ban_type, ban_value)
);

CREATE INDEX idx_access_bans_expiration
    ON access_bans (expires_at)
    WHERE expires_at IS NOT NULL;
