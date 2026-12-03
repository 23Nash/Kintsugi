# Weak topics: level, judges and practice next

On 2026-12-03, while speccing M5 ([#50](https://github.com/23Nash/Kintsugi/issues/50)), the owner answered decision 10 and chose how "practice next" works. Decision 11 is settled for now by what is synced.

## Decision

- **Overall level is worked out, with an override.** The owner's level comes from their rated first attempts, using the same solver as topic levels. A Settings field can replace it with a number, for example a Codeforces rating once the owner has one. The owner is unrated today, so the live Codeforces rating was not an option on its own.
- **Only Codeforces feeds topic stats.** AtCoder is not synced until M6, and HackerRank is practice only. Whether AtCoder joins topic stats is decided in M6.
- **Practice next uses the stored catalogue.** For the 2 weakest topics, the Topics screen offers up to 3 unsolved Codeforces problems from the catalogue in a target rating range, started like Today's suggestions. The plan's link to the Codeforces problemset page with a rating range in `tags` was never checked against the site.

## Consequences

- The override needs one nullable settings column. The migration only adds it, so nothing is dropped or rewritten.
- Topic levels are computed on every read, like review state. Changing a model constant later needs no data migration.
- Topic tags come only from the catalogue, so a problem missing from it (gym problems, for example) is left out of topic stats and counted as such.
