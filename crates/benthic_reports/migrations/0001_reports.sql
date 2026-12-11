CREATE TABLE abuse_reports (  
    id            INTEGER PRIMARY KEY AUTOINCREMENT,  
    reporter_id   TEXT    NOT NULL,          
    region_name   TEXT    NOT NULL,          
    abuser_id     TEXT,                      
    category      INTEGER NOT NULL,          
    check_flags   INTEGER NOT NULL DEFAULT 0,
    report_type   INTEGER NOT NULL DEFAULT 0,
    object_id     TEXT,                      
    position_x    REAL,  
    position_y    REAL,  
    position_z    REAL,  
    screenshot_id TEXT,                      
    summary       TEXT,  
    details       TEXT,  
    created_at    TEXT    NOT NULL DEFAULT (datetime('now')),  
    status        TEXT    NOT NULL DEFAULT 'open'  
                  CHECK (status IN ('open', 'reviewed', 'actioned', 'dismissed')),  
    reviewed_by   TEXT,  
    reviewed_at   TEXT  
);  
  
CREATE INDEX idx_reports_reporter ON abuse_reports(reporter_id);  
CREATE INDEX idx_reports_abuser   ON abuse_reports(abuser_id);  
CREATE INDEX idx_reports_status   ON abuse_reports(status);  
CREATE INDEX idx_reports_created  ON abuse_reports(created_at);
