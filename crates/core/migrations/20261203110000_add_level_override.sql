-- The owner's own overall level (for example a Codeforces rating). NULL means
-- the level is worked out from first attempts (docs/adr/0007).
ALTER TABLE settings ADD COLUMN level_override INTEGER
    CHECK (level_override IS NULL OR level_override BETWEEN 0 AND 4000);
