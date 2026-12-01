-- App settings: exactly one row. Defaults are the plan's provisional ones
-- (docs/adr/0003-mvp-uses-plan-defaults-provisionally.md).
CREATE TABLE settings (
    id                 INTEGER PRIMARY KEY CHECK (id = 1),
    daily_cap          INTEGER NOT NULL DEFAULT 3 CHECK (daily_cap BETWEEN 1 AND 20),
    struggle_threshold INTEGER NOT NULL DEFAULT 2 CHECK (struggle_threshold BETWEEN 1 AND 10),
    session_gap_secs   INTEGER NOT NULL DEFAULT 14400 CHECK (session_gap_secs BETWEEN 600 AND 86400),
    updated_at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

INSERT INTO settings (id) VALUES (1);
