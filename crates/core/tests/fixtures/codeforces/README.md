# Codeforces API fixtures

Recorded with `curl` from `https://codeforces.com/api/` on 2026-11-30, using the public handle `tourist`.

- Real responses: `user_status_recent.json` (`user.status?from=1&count=3`), `user_status_rated.json` (`from=3000&count=4`, problems with ratings), `user_info.json` (`user.info?handles=TOURIST`, trimmed to a few fields; shows the canonical handle case), `user_info_not_found.json`, `user_status_not_found.json`.
- Hand-written from a real submission's shape: `user_status_edge_cases.json` (an unknown verdict, a gym submission, a submission still judging with no `verdict`), `call_limit.json`, `html_error.html`.

Checked against the live API: responses are `{"status":"OK","result":…}` or `{"status":"FAILED","comment":…}`; `user.status` is newest first; `problem.rating` is optional; a missing handle is a `FAILED` with a "not found" comment.

`problemset_problems.json` is `problemset.problems` recorded on 2026-12-02 and trimmed to 5 problems (2292/H and 2292/G unrated; 4/A, 1/A and 1/B rated) with their `problemStatistics` entries. The full response is about 2 MB.
