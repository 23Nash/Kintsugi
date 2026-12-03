-- Where Solution folders go (NULL means <Documents>\Kintsugi Solutions) and
-- the port the Competitive Companion listener binds on 127.0.0.1.
ALTER TABLE settings ADD COLUMN solutions_root TEXT;
ALTER TABLE settings ADD COLUMN listener_port INTEGER NOT NULL DEFAULT 1327
    CHECK (listener_port BETWEEN 1024 AND 65535);

-- One Solution folder per problem. Separate from problems: a suggestion not
-- yet submitted has no problems row.
CREATE TABLE solution_folders (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    judge           TEXT NOT NULL REFERENCES judges (slug),
    external_id     TEXT NOT NULL CHECK (length(trim(external_id)) > 0),
    name            TEXT NOT NULL,
    url             TEXT NOT NULL,
    path            TEXT NOT NULL,
    source_file     TEXT NOT NULL,
    time_limit_ms   INTEGER,
    memory_limit_mb INTEGER,
    interactive     INTEGER NOT NULL DEFAULT 0 CHECK (interactive IN (0, 1)),
    input_kind      TEXT NOT NULL DEFAULT 'stdin',
    output_kind     TEXT NOT NULL DEFAULT 'stdout',
    created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (judge, external_id)
) STRICT;
