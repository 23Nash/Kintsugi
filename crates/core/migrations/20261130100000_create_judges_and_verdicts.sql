-- Judges the app knows. Whether a judge can sync is decided by which Rust
-- adapters exist, not by a column.
CREATE TABLE judges (
    slug       TEXT PRIMARY KEY CHECK (length(slug) > 0 AND slug NOT GLOB '*[^a-z0-9-]*'),
    name       TEXT NOT NULL CHECK (length(trim(name)) > 0),
    base_url   TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
) STRICT;

INSERT INTO judges (slug, name, base_url) VALUES
    ('codeforces', 'Codeforces', 'https://codeforces.com'),
    ('atcoder', 'AtCoder', 'https://atcoder.jp');

-- The verdict kinds the UI shows. A lookup table, not a CHECK, so adding one
-- later is an INSERT instead of a table rebuild. The judge's own string is
-- kept in submissions.raw_verdict.
CREATE TABLE verdicts (key TEXT PRIMARY KEY) STRICT;

INSERT INTO verdicts (key) VALUES
    ('accepted'), ('wrong'), ('time'), ('memory'), ('runtime'), ('compile'), ('pending'), ('other');
