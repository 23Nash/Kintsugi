-- The owner's handles on each judge. Several per judge are allowed.
CREATE TABLE accounts (
    id         INTEGER PRIMARY KEY,
    judge      TEXT NOT NULL REFERENCES judges (slug),
    handle     TEXT NOT NULL CHECK (length(trim(handle)) > 0),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (judge, handle COLLATE NOCASE)
) STRICT;

-- Sync progress, one row per account. cursor_id is the highest judge
-- submission id below which everything is final; NULL until the first full
-- history download completes.
CREATE TABLE sync_state (
    account_id      INTEGER PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
    cursor_id       INTEGER,
    last_attempt_at TEXT,
    last_success_at TEXT,
    last_error      TEXT
) STRICT;
