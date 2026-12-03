-- Why a failed action was recorded. Only 'editorial' ("I read the editorial"),
-- only on failed rows. Existing rows keep NULL; nothing is dropped or rewritten.
ALTER TABLE owner_actions ADD COLUMN reason TEXT
    CHECK (reason IS NULL OR (reason = 'editorial' AND kind = 'failed'));
