# Review rules for a beginner

On 2026-12-02 the owner answered 4 review questions that were left open. The owner is a beginner who will often read editorials and re-solve from memory, so each answer chooses the stricter path. These answers replace row 1 of [ADR 0003](0003-mvp-uses-plan-defaults-provisionally.md) and the default cutoff in [ADR 0004](0004-track-failures-from-first-handle.md).

## Decision

- **Failures from the last 30 days count.** When `settings.track_failures_since` is NULL, the cutoff is 30 days before the start of the UTC day of the earliest `accounts.created_at`. The date the owner sets in Settings still overrides it. This means Today has work on the first day.
- **Gold needs at least 2 full days.** A clean re-solve of a Broken problem becomes its first review only if it comes 48 hours or more after the failure. Before that, it is practice. Under ADR 0003 the threshold was 36 hours, half the 3-day step. Later steps keep the half-interval rule.
- **A struggle on a Mastered problem breaks it again.** An attempt with 2 or more wrong submissions before AC is Failed (see `GLOSSARY.md`). So on a Mastered problem it counts as a lapse: the problem becomes Broken at step 0. Its `repaired_at` is kept (ADR 0003 row 16). Today the fold ignores it.
- **"I read the editorial" is an owner action** on the problem detail screen. It counts as a failure at the moment it is recorded. A clean AC soon after it is then practice, not gold. It is stored separately from "Failed" so the history shows the reason.

## Consequences

- The editorial action needs a schema change, because `owner_actions.kind` has a CHECK constraint that lists every allowed value. A table rebuild rewrites data. A nullable column added to `failed` rows does not. On 2026-12-02 the owner chose the nullable column: the action is stored as a `failed` row with its reason set to editorial, and existing rows keep NULL. The migration only adds the column, so it drops and rewrites nothing.
- Each rule is a change to the fold or the cutoff query. Review state is recomputed on read, so existing data needs no migration.
