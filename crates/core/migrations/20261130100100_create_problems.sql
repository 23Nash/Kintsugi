-- One row per problem on a judge. external_id is defined by each adapter;
-- for Codeforces it is "{contestId}/{index}", e.g. "1950/C".
CREATE TABLE problems (
    id            INTEGER PRIMARY KEY,
    judge         TEXT NOT NULL REFERENCES judges (slug),
    external_id   TEXT NOT NULL CHECK (length(trim(external_id)) > 0),
    contest_id    TEXT,
    problem_index TEXT,
    name          TEXT NOT NULL CHECK (length(trim(name)) > 0),
    url           TEXT,
    rating        INTEGER CHECK (rating IS NULL OR rating >= 0), -- the judge's own scale
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (judge, external_id),
    UNIQUE (id, judge) -- parent key for the submissions composite foreign key
) STRICT;
