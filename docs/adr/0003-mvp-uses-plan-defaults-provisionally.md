# MVP uses the plan's defaults, provisionally

The owner wants a usable MVP before settling the open decisions in `docs/plan/steps.md`. On 2026-11-30 they chose to build it with every listed default and to revisit the decisions after trying the app. This ADR records which defaults the MVP code assumes, so each can be found and changed later. None of them is final.

## MVP scope

Add a Codeforces handle in Settings, sync, browse the Problems list, and work the Today queue with Solved, Failed, Skip and Snooze buttons. Topics, AtCoder, keyboard shortcuts, filters and the design-system follow-ups wait. It is built in one session and one PR, not through `/orchestrate`.

## Defaults assumed

| #   | Decision                              | MVP assumes                                                                                          | Where it lives                                     |
| --- | ------------------------------------- | ---------------------------------------------------------------------------------------------------- | -------------------------------------------------- |
| 1   | Same-sitting WA then AC is Repaired?  | No. A pass sooner than half the step's interval after the failure is practice.                       | `crates/core/src/review/schedule.rs`               |
| 2   | What counts as struggling             | 2 or more rejected submissions before AC. TLE, MLE and RE count like WA; CE and Skipped are ignored. | `review/attempt.rs`, `settings.struggle_threshold` |
| 3   | Ladder and daily load                 | 3, 10, 30, 90 days; 3 reviews a day                                                                  | `review/schedule.rs`, `settings.daily_cap`         |
| 4   | Remove `panic = "abort"`              | Answered: removed in M0 (`bf768bc`)                                                                  | `Cargo.toml`                                       |
| 5   | M4a alongside M1                      | Superseded: the MVP builds a minimal shell itself                                                    | `src/features/shell/`                              |
| 6   | Sync timing                           | Manual only in the MVP; on-launch sync comes later                                                   | `src/features/settings/`                           |
| 9   | TLS library                           | `ring` through rustls, Tauri's own choice, to avoid an aws-lc build on Windows                       | `crates/core/Cargo.toml`                           |
| 13  | Gym, virtual and practice submissions | Count the same as contest ones                                                                       | `crates/core/src/sync/codeforces.rs`               |
| 14  | Feature folders                       | Flat, one per feature                                                                                | `src/features/`                                    |
| 16  | Gold kept after a later lapse         | Yes, `repaired_at` is kept                                                                           | `review/schedule.rs`                               |

Decision 8 was answered by giving cloud sessions on the `Kintsugi` environment access to `codeforces.com`; the test fixtures are trimmed real responses recorded on 2026-11-30.

Schema questions: only Codeforces and AtCoder are seeded as judges. Manual attempts and topics are not in the MVP.

## Consequences

- Each default above is a constant or a settings column, so changing one is a code edit or an `UPDATE`, not a data migration. Review state is rebuilt from submissions and owner actions after every change.
- When the owner answers a decision, a new ADR supersedes the matching row here.

- Partly superseded by [ADR 0004](0004-track-failures-from-first-handle.md): failures before the first handle was added are history, not reviews.
- Row 1 superseded by [ADR 0006](0006-review-rules-for-a-beginner.md): gold needs 48 hours, not 36.
