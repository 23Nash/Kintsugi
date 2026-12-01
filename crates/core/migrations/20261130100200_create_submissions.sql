-- Every submission, synced or (later) logged by hand. Problem status and
-- review state are derived from these rows, never stored on them.
CREATE TABLE submissions (
    id           INTEGER PRIMARY KEY,
    problem_id   INTEGER NOT NULL,
    judge        TEXT NOT NULL,
    external_id  TEXT CHECK (external_id IS NULL OR length(trim(external_id)) > 0),
    source       TEXT NOT NULL CHECK (source IN ('sync', 'manual', 'import')),
    verdict      TEXT NOT NULL REFERENCES verdicts (key),
    raw_verdict  TEXT,
    language     TEXT,
    submitted_at TEXT NOT NULL CHECK (
        submitted_at GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9].[0-9][0-9][0-9]Z'
    ),
    time_ms      INTEGER CHECK (time_ms IS NULL OR time_ms >= 0),
    memory_bytes INTEGER CHECK (memory_bytes IS NULL OR memory_bytes >= 0),
    created_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (problem_id, judge) REFERENCES problems (id, judge) ON DELETE CASCADE,
    CHECK (source <> 'sync' OR external_id IS NOT NULL),
    UNIQUE (judge, external_id) -- idempotent sync; NULLs (manual rows) are distinct
) STRICT;

CREATE INDEX submissions_problem_time ON submissions (problem_id, submitted_at);
CREATE INDEX submissions_time ON submissions (submitted_at);
