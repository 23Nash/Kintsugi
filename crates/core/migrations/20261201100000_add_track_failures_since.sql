-- The date before which failures stay history and never break a problem.
-- NULL means the start of the UTC day the earliest account was added
-- (docs/adr/0004-track-failures-from-first-handle.md).
ALTER TABLE settings ADD COLUMN track_failures_since TEXT;
