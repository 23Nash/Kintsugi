-- The owner's own actions on a problem: an append-only log. Review state is
-- recomputed from these plus submissions, so rows are never edited.
CREATE TABLE owner_actions (
    id         INTEGER PRIMARY KEY,
    problem_id INTEGER NOT NULL REFERENCES problems (id) ON DELETE CASCADE,
    kind       TEXT NOT NULL CHECK (kind IN ('solved', 'failed', 'skip', 'unskip', 'snooze')),
    until_at   TEXT, -- snooze only
    created_at TEXT NOT NULL CHECK (
        created_at GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9].[0-9][0-9][0-9]Z'
    ),
    CHECK ((kind = 'snooze') = (until_at IS NOT NULL))
) STRICT;

CREATE INDEX owner_actions_problem ON owner_actions (problem_id, created_at);
