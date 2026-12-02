-- The judge's own problem catalogue, refreshed by sync. Kept for suggestions
-- and for topic analysis. external_id matches problems.external_id.
CREATE TABLE problemset (
    judge         TEXT NOT NULL REFERENCES judges (slug),
    external_id   TEXT NOT NULL CHECK (length(trim(external_id)) > 0),
    contest_id    TEXT,
    problem_index TEXT,
    name          TEXT NOT NULL,
    rating        INTEGER CHECK (rating IS NULL OR rating >= 0),
    solved_count  INTEGER NOT NULL DEFAULT 0,
    tags          TEXT NOT NULL DEFAULT '[]', -- raw judge tags as a JSON array
    PRIMARY KEY (judge, external_id)
) STRICT, WITHOUT ROWID;

-- When each external source was last fetched. source is e.g. 'codeforces.problemset'.
CREATE TABLE fetch_record (
    source     TEXT PRIMARY KEY,
    fetched_at TEXT NOT NULL
) STRICT;
