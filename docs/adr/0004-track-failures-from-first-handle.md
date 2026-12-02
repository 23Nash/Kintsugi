# Track failures from the day the first handle was added

Supersedes the part of [ADR 0003](0003-mvp-uses-plan-defaults-provisionally.md) under which every failed attempt in a synced history became Broken (rows 1 to 3 of its table assumed the whole history is reviewed).

The owner decided on 2026-12-01 that failures from before they started using Kintsugi stay in history but are never reviewed. A live run on a public handle with 11,248 submissions gave 556 Broken problems and 610 due on day one, which the daily cap hid but never drained.

## Decision

- `settings.track_failures_since` holds an ISO UTC date, or NULL. NULL means the start of the UTC day of the earliest `accounts.created_at`. With no accounts there is no cutoff.
- The review fold treats a Failed or Struggled attempt before the cutoff as history: a struggled AC still sets `solved`, but the problem stays untracked. Owner actions are unaffected, so a "Failed" action before the cutoff still breaks a problem.
- Nothing else is stored. Review state is folded on every read, so moving the date changes Today and Problems at once, with no migration or re-sync.
- The owner sees and changes the date in Settings; clearing it restores the default.

## Consequences

- The migration only adds a nullable column; existing rows are untouched.
- Removing every handle removes the default cutoff, so old failures count again until a handle is added.
- The default cutoff is superseded by [ADR 0006](0006-review-rules-for-a-beginner.md): it now starts 30 days earlier.
