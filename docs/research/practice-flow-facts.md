# Practice flow facts

Checked on 2026-12-02 by an agent

Scope: facts for the planned flow (Competitive Companion to local app, Java folder, Zed, test-on-save, Codeforces sync). Primary sources only. UNVERIFIED marks a claim not confirmed against a primary source.

Pins used: Competitive Companion commit `df90fab` (master on 2026-12-02), Zed commit `ce4f619` (main on 2026-12-02).

## 1a. Competitive Companion JSON format

The extension POSTs one JSON object per problem. Example and field list: [README L171-241](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/README.md#L171-L241).

Example (Codeforces 954G), trimmed to the shape:

```json
{
  "name": "G. Castle Defense",
  "group": "Codeforces - Educational Codeforces Round 40 (Rated for Div. 2)",
  "url": "https://codeforces.com/problemset/problem/954/G",
  "interactive": false,
  "memoryLimit": 256,
  "timeLimit": 1500,
  "tests": [{ "input": "5 0 6\n5 4 3 4 9\n", "output": "5\n" }],
  "testType": "single",
  "input": { "type": "stdin" },
  "output": { "type": "stdout" },
  "languages": {
    "java": { "mainClass": "Main", "taskClass": "GCastleDefense" }
  },
  "batch": { "id": "123e67c8-03c6-44a4-a3f9-5918533f9fb2", "size": 1 }
}
```

Source: [README L174-214](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/README.md#L174-L214).

Fields, from [README L220-241](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/README.md#L220-L241):

- `name` string: full problem name, display only. Codeforces form is `"<letter>. <title>"`.
- `group` string: `<judge> - <category>`, hyphen dropped when category is empty. For Codeforces the category is the contest name.
- `url` string: link to the problem on the judge.
- `interactive` boolean, optional.
- `memoryLimit` number: MB.
- `timeLimit` number: ms.
- `tests` array of `{input, output}` strings. Both must end with `\n`.
- `testType` string: `"single"` or `"multiNumber"`.
- `input` object: `{type:"stdin"}`, `{type:"file", fileName}` or `{type:"regex", pattern}`.
- `output` object: `{type:"stdout"}` or `{type:"file", fileName}`.
- `languages.java`: `mainClass` (outer class name) and `taskClass` (class-name-safe version of the problem name, never equal to `mainClass`).
- `batch`: `id` (UUIDv4 shared by all problems of a batch), `size` (1 for a problem parser, problem count for a contest parser).

Implementation facts that matter:

- `TaskBuilder` defaults: `memoryLimit` 1024, `timeLimit` 1000, `mainClass` "Main", stdin and stdout ([TaskBuilder.ts L12-41](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/models/TaskBuilder.ts#L12-L41)).
- `Test` strips trailing whitespace per line and guarantees a final `\n` on non-empty data ([Test.ts L10-24](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/models/Test.ts#L10-L24)).
- `taskClass` is derived from the name: Cyrillic transliterated, non-alphanumerics removed, words capitalised, falls back to `Task` ([TaskBuilder.ts L123-143](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/models/TaskBuilder.ts#L123-L143)).
- Codeforces `timeLimit` is seconds x 1000 and `memoryLimit` is parsed MB ([CodeforcesProblemParser.ts L80-86](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/problem/CodeforcesProblemParser.ts#L80-L86)). Samples come from `.input pre` and `.output pre` ([L104-109](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/problem/CodeforcesProblemParser.ts#L104-L109)).
- Codeforces `input`/`output` become `file` type when the page header is not stdin/stdout ([L88-102](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/problem/CodeforcesProblemParser.ts#L88-L102)). The app must handle `input.type != "stdin"` (rare, old problems).

## 1b. Method, path, ports

- Method POST, path `/`: [README L167](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/README.md#L167) and [Host.ts L13-17](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/hosts/Host.ts#L13-L17).
- URL is `http://localhost:<port>/`, header `Content-Type: application/json`, body is the raw JSON: [CustomHost.ts L8-15](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/hosts/CustomHost.ts#L8-L15).
- Default ports: 1327 (cpbooster), 4244 (Hightail), 6174 (Mind Sport), 10042 (acmX), 10043 (Caide and AI Virtual Assistant), 10045 (CP Editor), 27121 (Competitive Programming Helper): [hosts.ts L7-15](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/hosts/hosts.ts#L7-L15).
- Extra legacy host on 4243 (CHelper). Body there is the text `json\n<JSON>`, not plain JSON: [CHelperHost.ts L3-8](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/hosts/CHelperHost.ts#L3-L8).
- It sends to every port at once (6 parallel at most), not to the first one that answers: [background.ts L92-101](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/background.ts#L92-L101). If CP Editor or another listed tool runs, it receives the problem too.
- Custom ports: yes, comma-separated list in the extension options page ("Custom ports"): [options.html L60-70](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/options.html#L60-L70), [options.ts L100-117](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/options.ts#L100-L117). Custom ports are added to the defaults, not instead of them: [hosts.ts L17-21](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/hosts/hosts.ts#L17-L21).
- Each request aborts after `requestTimeout`, default 500 ms, user-editable: [config.ts L11-16](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/utils/config.ts#L11-L16), [Host.ts L6-17](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/hosts/Host.ts#L6-L17). The listener should read the body and reply fast.
- The extension needs the `http://localhost/` host permission. If missing, the page shows "Competitive Companion does not have permission to send problems to localhost": [background.ts L80-89](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/background.ts#L80-L89).
- Reference listener: [jmerle/competitive-companion-example](https://github.com/jmerle/competitive-companion-example) (linked from README L167).

## 1c. Problem statement text

No. The `Task` class has exactly these fields: name, group, url, interactive, memoryLimit, timeLimit, tests, testType, input, output, languages, batch ([Task.ts L45-58](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/models/Task.ts#L45-L58)). The README format lists none either ([README L220-241](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/README.md#L220-L241)). The `url` field is the only link back to the statement.

## 1d. Supported sites

Support table: [README L45-164](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/README.md#L45-L164). Registered parsers: [parsers.ts](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/parsers.ts) L184-185 (AtCoder), L208-209 (Codeforces), L264-265 (HackerRank).

- Codeforces problem parser: [CodeforcesProblemParser.ts](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/problem/CodeforcesProblemParser.ts). Match patterns ([L11-17](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/problem/CodeforcesProblemParser.ts#L11-L17)) include `/contest/*/problem/*`, `/problemset/problem/*/*`, `/gym/*/problem/*`, `/group/*/contest/*/problem/*`, `/problemsets/acmsguru/problem/*/*`, `/edu/course/*/lesson/*/*/practice/contest/*/problem/*`, `/problemset/gymProblem/*`. So problemset, contest and gym are all covered.
- Codeforces contest parser (all problems of a contest page, batch size = problem count): [CodeforcesContestParser.ts L14-21](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/contest/CodeforcesContestParser.ts#L14-L21).
- HackerRank: yes. [HackerRankProblemParser.ts L8](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/problem/HackerRankProblemParser.ts#L8) matches `hackerrank.com/challenges/*/problem*` and `hackerrank.com/contests/*/challenges/*`. Time limit is hard-coded 4000 ms and memory 512 MB, not read from the page ([L23-24](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/problem/HackerRankProblemParser.ts#L23-L24)). Tests are read from the sample input/output blocks ([L29-41](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/problem/HackerRankProblemParser.ts#L29-L41)). Contest parser: [HackerRankContestParser.ts](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/contest/HackerRankContestParser.ts).
- AtCoder: yes. [AtCoderProblemParser.ts L8](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/problem/AtCoderProblemParser.ts#L8) matches `atcoder.jp/contests/*/tasks/*`. Contest parser: [AtCoderContestParser.ts](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/parsers/contest/AtCoderContestParser.ts).
- LeetCode: not supported. It is absent from the README table and there is no LeetCode file under `src/parsers/` at the pinned commit ([tree listing via GitHub API](https://api.github.com/repos/jmerle/competitive-companion/git/trees/df90fabb52e8f566ea3382405e22d246af5d6a69?recursive=1)). The maintainer rejects sites that require "complete this function or class" code: [issue #245](https://github.com/jmerle/competitive-companion/issues/245). Duplicate requests closed pointing to it: [#664](https://github.com/jmerle/competitive-companion/issues/664), [#677](https://github.com/jmerle/competitive-companion/issues/677), [#724](https://github.com/jmerle/competitive-companion/issues/724). Open report from 2026-06-06: [#747](https://github.com/jmerle/competitive-companion/issues/747) (no parser, extension alerts it cannot pick one). So there are no LeetCode tests to describe.

## 1e. Listener not running

The browser shows no error. A failed `fetch` is swallowed in `doSend` ([Host.ts L18-20](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/hosts/Host.ts#L18-L20)), results are collected with `Promise.allSettled` ([background.ts L100-101](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/background.ts#L100-L101)), and `SendTaskDone` is sent regardless ([L106](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/background.ts#L106)). The page only alerts on parser errors or when no parser matches ([content.ts L69-82, L98-108](https://github.com/jmerle/competitive-companion/blob/df90fabb52e8f566ea3382405e22d246af5d6a69/src/content.ts#L69-L108)). Design consequence: the app cannot tell the owner "extension sent nothing" and the owner sees no failure. Show listener status inside the app.

## 2. Codeforces Java

Direct reads of codeforces.com HTML pages (apiHelp, blog, submit, help) returned HTTP 403 with a Cloudflare "Just a moment" challenge. Not bypassed. The JSON API answered normally.

- Java versions seen in live data: the 20000 newest submissions of contest 2292 (2026-11-27 to 2026-12-02) carry `programmingLanguage` "Java 21" (914 submissions) and "Java 8" (113). No "Java 25", "Java 17" or other Java string appeared. Source: [live response](https://codeforces.com/api/contest.status?contestId=2292&from=1&count=20000) (tallied locally). This shows what judges accept now. It is not the language dropdown, which was not readable. UNVERIFIED as the complete current list.
- Re-checked 2026-12-02: `problemset.recentStatus?count=1000` (1000 newest submissions across all contests) shows `programmingLanguage` "Java 21" (43) and "Java 8" (8) only ([live response](https://codeforces.com/api/problemset.recentStatus?count=1000)). Same two strings as above. Still not the dropdown, so the complete list stays UNVERIFIED. A later attempt to read `codeforces.com/apiHelp`, `/apiHelp/objects` and a blog entry returned HTTP 403 again; not bypassed.
- Class name rule: UNVERIFIED. No readable primary source. Web searches this pass found no Codeforces help text on it either; the only Codeforces material surfaced was a blog thread saying the main class must be in the default package (no `package` line), not read directly. A web search summary cites blog entries [109272](https://codeforces.com/blog/entry/109272) and [60120](https://codeforces.com/blog/entry/60120) as saying the judge finds the single public class by regex and any name works. Not read, authors not confirmed as staff. Treat "any public class name" as a lead only. Safe choice for the app: `public class Main`, one public top-level class, helpers as non-public or static nested classes.

## 3. Codeforces API

Docs page [codeforces.com/apiHelp](https://codeforces.com/apiHelp) is behind the 403 challenge. Everything below is from live API responses unless marked.

`problemset.problems`, live response, trimmed ([source](https://codeforces.com/api/problemset.problems?tags=implementation)):

```json
{
  "status": "OK",
  "result": {
    "problems": [
      {
        "contestId": 2292,
        "index": "A",
        "name": "Picnic for Two",
        "type": "PROGRAMMING",
        "tags": ["implementation", "math"]
      },
      {
        "contestId": 2290,
        "index": "D",
        "name": "Letters Down",
        "type": "PROGRAMMING",
        "tags": [
          "data structures",
          "dsu",
          "greedy",
          "implementation",
          "strings"
        ]
      }
    ],
    "problemStatistics": [
      { "contestId": 2292, "index": "A", "solvedCount": 14006 },
      { "contestId": 2290, "index": "D", "solvedCount": 11523 }
    ]
  }
}
```

- `Problem` keys seen across 3081 results: `contestId`, `index`, `name`, `type` (only `PROGRAMMING` seen), `tags`, `rating` (absent on 49 of 3081), `points` (only some). Source: [live response](https://codeforces.com/api/problemset.problems?tags=implementation).
- `ProblemStatistics` keys: `contestId`, `index`, `solvedCount`. The two arrays have the same length and order, so zip by position or join on `(contestId, index)`. Checked on the full list of 11549 problems: [live response](https://codeforces.com/api/problemset.problems).
- Filter by rating: no. `?rating=800` returned the same 3081 problems with mixed ratings ([live test](https://codeforces.com/api/problemset.problems?tags=implementation&rating=800)). `tags` does filter (semicolon-separated, AND): `tags=implementation;math` returned 761 problems ([live](https://codeforces.com/api/problemset.problems?tags=implementation;math)). Filter rating and sort by `solvedCount` client-side. Observed order is newest contest first, not by solved count.
- Example: in the full list, 1876 problems have rating 800 to 1000. Top by `solvedCount`: 4A Watermelon (756480), 71A Way Too Long Words (549430), 231A Team (471448). Computed locally from the live response.
- `user.status` result item keys seen: `id`, `contestId`, `creationTimeSeconds`, `relativeTimeSeconds`, `problem` (same Problem shape), `author` (`participantType`, `members[].handle`, ...), `programmingLanguage`, `verdict`, `testset`, `passedTestCount`, `timeConsumedMillis`, `memoryConsumedBytes`. Source: [live response](https://codeforces.com/api/user.status?handle=tourist&from=1&count=2). Params `from` and `count` work.
- Solved problem: submission with `verdict == "OK"` keyed by `problem.contestId` + `problem.index`. Verdict values seen: `OK`, `WRONG_ANSWER`, `TIME_LIMIT_EXCEEDED`, `COMPILATION_ERROR`, `RUNTIME_ERROR`, `MEMORY_LIMIT_EXCEEDED`, `CHALLENGED`, `TESTING`, `SKIPPED` ([contest.status live](https://codeforces.com/api/contest.status?contestId=2292&from=1&count=20000)). `verdict` may be absent while queued: UNVERIFIED. Checked 2026-12-02: 0 of 1000 submissions from [problemset.recentStatus](https://codeforces.com/api/problemset.recentStatus?count=1000) lack the `verdict` key (11 have `TESTING`, 8 `PARTIAL`), and 0 of 1000 from [contest.status for contest 2286](https://codeforces.com/api/contest.status?contestId=2286&from=1&count=1000), which was in phase CODING at the time. So a submission in the testing state carries `verdict: "TESTING"` in live data. Whether a not-yet-started queued one omits the key was not observed; treat `verdict` as optional in the parser (`Option<String>`) and ignore `TESTING` and missing as "not final". `testset` is `TESTS` or `PRETESTS`.
- Bad handle responds `{"status":"FAILED","comment":"..."}` with HTTP 400 ([live](https://codeforces.com/api/user.status?handle=this_handle_does_not_exist_zzzq1)).
- Rate limit: UNVERIFIED. Recalled and echoed by a search summary of apiHelp: one request per 2 seconds, over-limit returns `FAILED` with comment "Call limit exceeded". Not read from the page (apiHelp returned 403 again on 2026-12-02). A web search summary of the apiHelp snippet repeated "at most 1 time per two seconds" and "Call limit exceeded"; a search tool summary is not the page. Still UNVERIFIED. In a live test, 3 `user.info` calls within about 1 second all returned OK, so the limit was not enforced at that rate, which does not disprove it. Space calls by at least 2 s.

## 4. HackerRank

- Java class name: "If you use Java, C#, or Scala, you must name your main class `Solution`." Source: HackerRank candidate support FAQ ["Why does my Java, C#, or Scala code work in my IDE but fail in the test interface?"](https://candidatesupport.hackerrank.com/articles/2859650598-frequently-asked-questions-during-the-test). This is the assessment (tests) product. That `Main` fails is UNVERIFIED; the page only states `Solution` is required. Practice-site editor templates are JavaScript-rendered and were not readable, so the practice-site rule is UNVERIFIED but expected to match.
- Re-checked 2026-12-02. [Execution Environment](https://support.hackerrank.com/articles/6693750503-execution-environment) lists Java (Sun Java 1.7.0_80), Java 8 (OpenJDK 8u472), Java 15 (OpenJDK 15.0.2), Java 17 (OpenJDK 17.0.10), Java 21 (OpenJDK 21.0.4), 4 s time; it has no Java class-name or compile-command text (only Erlang and Groovy name rules). [Supported Programming Languages](https://candidatesupport.hackerrank.com/articles/2200226909-supported-programming-languages) has no Java class-name text. The practice problem [Guessing the Primary Class Name of Java](https://www.hackerrank.com/challenges/guessing-the-primary-class-name-of-java/problem) defines "primary class" as the public class or the one with `main`, and states no naming rule. Net: `Solution` required is confirmed for assessments only; whether `public class Main` is rejected stays UNVERIFIED. Safe choice for the app: `public class Solution` for HackerRank folders. An unauthenticated read of the site's `/rest/contests/.../challenges/...` JSON was blocked by the permission system and not retried.
- Public API for a user's own submissions or solved practice problems: none found. The documented API is "HackerRank for Work" (Test, Interviews, Users, Teams, User Membership, Test Candidates, Questions), token from an enterprise account: [API overview](https://support.hackerrank.com/articles/2067417637-api-overview). Nothing in it covers practice-site submissions. The docs site [hackerrank.com/work/apidocs](https://www.hackerrank.com/work/apidocs) rendered empty (JavaScript), so endpoint-level absence is UNVERIFIED. [hackerrank.com/api/docs](https://www.hackerrank.com/api/docs) returned an error page.

## 5. LeetCode

- Submission model (`class Solution` method vs stdin/stdout): UNVERIFIED from first-party pages. leetcode.com/faq, support.leetcode.com and leetcode.com/discuss returned HTTP 403 to automated fetches. A search summary of the LeetCode FAQ says the judge runs all test cases in one program instance and statics must be reset in the called method or constructor, which implies a method-call model. Not read directly.
- Third-party description from the Competitive Companion maintainer: LeetCode requires code in "predefined functions or classes" instead of free stdin/stdout programs: [issue #245](https://github.com/jmerle/competitive-companion/issues/245). Not first-party.
- Official public API for a user's submissions: no official one found. LeetCode posts about a public API were not readable ([discuss thread](https://leetcode.com/discuss/general-discussion/1297705/is-there-public-api-endpoints-available-for-leetcode/), 403). Only unofficial wrappers and the undocumented `https://leetcode.com/graphql` endpoint appeared in search. UNVERIFIED that none exists.

## 6. Zed on Windows

- There is a `zed` CLI on Windows. Docs: "The CLI is included with Zed. Add Zed's installation directory to your PATH, or use the full path to `zed.exe`." ([docs/src/reference/cli.md L16](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/docs/src/reference/cli.md#L16)).
- Two executables: the editor is `{app}\Zed.exe`; the CLI is `cli.exe` renamed to `{app}\bin\zed.exe` at bundle time ([script/bundle-windows.ps1 L238](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/script/bundle-windows.ps1#L238), [zed.iss L68-69](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/crates/zed/resources/windows/zed.iss#L68-L69)). The CLI finds the editor at `../Zed.exe` ([crates/cli/src/main.rs L1225-1227](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/crates/cli/src/main.rs#L1225-L1227)). Spawn `bin\zed.exe`, not `Zed.exe`.
- Install dir: installer default is `{autopf}\Zed` with `PrivilegesRequired=lowest` ([zed.iss L38-39](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/crates/zed/resources/windows/zed.iss#L38-L39)). Optional "add to PATH" task appends `{app}\bin` to the user PATH ([L62](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/crates/zed/resources/windows/zed.iss#L62), [L1253](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/crates/zed/resources/windows/zed.iss#L1253)). On the owner's machine (local check, not a doc): `zed` resolves to `C:\Users\Admin\AppData\Local\Programs\Zed\bin\Zed.exe`, and `...\Programs\Zed\Zed.exe` exists.
- Usage `zed [OPTIONS] [PATHS]...`. Open a folder as a workspace: `zed <dir>`. Several paths at once are allowed, so `zed <dir> <dir>\Main.java` opens the folder and the file ([cli.md L20-42](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/docs/src/reference/cli.md#L20-L42)). Line and column: `file:42:10` ([L44-49](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/docs/src/reference/cli.md#L44-L49)).
- Window behaviour: `-n/--new` opens in a new window ([L64-70](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/docs/src/reference/cli.md#L64-L70)); `-a/--add` adds to the existing project ([L72-80](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/docs/src/reference/cli.md#L72-L80)); `-r/--reuse` replaces the current workspace ([L82-88](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/docs/src/reference/cli.md#L82-L88)). Without a flag, folders open in the current window's sidebar by default, changeable with `cli_default_open_behavior` ([cli.md L98](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/docs/src/reference/cli.md#L98), [windows-and-projects.md L65-79](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/docs/src/windows-and-projects.md#L65-L79)). One window per problem needs `-n`.
- `-w/--wait` blocks: "Wait for all of the given paths to be opened/closed before exiting. When opening a directory, waits until the created window is closed" ([crates/cli/src/main.rs L69-72](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/crates/cli/src/main.rs#L69-L72); [cli.md](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/docs/src/reference/cli.md) Options, `-w`). Do not use it from the app. `zed.exe --help` on the owner's machine lists the same `-w, --wait` flag, plus `-n/--new`, `-a/--add`, `-e/--existing`, `--foreground`.
- Source of the non-blocking default: without `--wait` the CLI sends `CliRequest::Open{wait: false,...}`, loops on responses until the app replies `CliResponse::Exit{status}`, then calls `std::process::exit(status)` ([main.rs L675-760](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/crates/cli/src/main.rs#L675-L760)). Exit code is the app's reply status; docs say 0 success, 1 error.
- The Windows docs page [zed.dev/docs/windows](https://zed.dev/docs/windows) mentions only the installer and `winget install -e --id ZedIndustries.Zed`, no CLI usage. The repo source for it: [docs/src/windows.md](https://github.com/zed-industries/zed/blob/ce4f6196546f5df075a4a82d6b4a7481c6e30f60/docs/src/windows.md).
- Verified locally on 2026-12-02 (throwaway folder `%TEMP%\kintsugi-zed-test` with a one-line `Main.java`, deleted after; whether Zed was already running before the first call was not recorded): `bin\zed.exe <dir> <dir>\Main.java` without `--wait` returned and exited 0 while the window stayed open.
  - First call (PowerShell `Start-Process`, 60 s wait): 5245 ms, exit code 0. Likely includes Zed startup.
  - Two further calls (Git Bash `time timeout 60 zed.exe ...`): 0.137 s and 0.116 s, exit 0 each.
  - Design consequence: spawn without `--wait`, expect up to about 5 s on a cold start, well under 60 s. Do not hold the UI on it; spawn detached and treat exit 0 as "opened". The window-open itself is not checked by exit code.

## 7. Java launching

- `java Main.java` is source-file mode: "compiled into memory, and the first class found in the source file is executed", informally `javac -d <memory> ...` then `java -cp <memory> ...`. Source: [java tool reference, JDK 25, "Source-File Mode"](https://docs.oracle.com/en/java/javase/25/docs/specs/man/java.html) and [JEP 330](https://openjdk.org/jeps/330) (delivered in JDK 11).
- Execution rule in JDK 25: the class run is "the first top-level class found in the source file" and it must have a `main` ([java man page, JDK 25](https://docs.oracle.com/en/java/javase/25/docs/specs/man/java.html)). With `public class Main` first in `Main.java` this holds. Put helper classes after it.
- Multi-file: [JEP 458](https://openjdk.org/jeps/458) (delivered in JDK 22) lets the launcher also compile other `.java` files found in the source tree, in memory. Not needed for a one-file Main.java.
- Recompile per run: yes by design. Each launch compiles into an in-memory cache that lives only for that launch ([JEP 458, launch procedure](https://openjdk.org/jeps/458): "store the resulting class files in an in-memory cache"). Neither doc describes a cache that survives between launches.
- Measured on the owner's machine, JDK 25.0.1 (local timing, not a doc), 1 sample test, 8 runs: `java Main.java` median 817 ms per run; `javac -d out Main.java` once 939 ms, then `java -cp out Main` median 190 ms per run.
- Design consequence: with N tests per save, `javac` once then `java -cp out Main` N times costs about 940 + 190 N ms. `java Main.java` N times costs about 820 N ms. Break-even is at 2 tests; use javac then java.
- Local: `java -version` reports 25.0.1 LTS on the owner's machine.

## Open or unverified

UNVERIFIED claims:

- Codeforces complete current Java language list (only "Java 21" and "Java 8" seen in live submissions, 1000 newest across contests plus 20000 from contest 2292; dropdown unreadable, codeforces.com HTML pages return 403, retried 2026-12-02).
- Codeforces Java class name rule (must it be `Main`, any public class): no primary source readable. Use `public class Main`.
- Codeforces API documented rate limit (one request per 2 seconds recalled, not read from apiHelp, 403 again); apiHelp object docs for `Problem`, `ProblemStatistics`, `Submission` not read, fields taken from live responses instead.
- Whether `verdict` is absent while a submission is queued: not observed in 2000 live submissions (`TESTING` is present when testing). Parse `verdict` as optional.
- HackerRank: that `Main` fails (only "must name your main class Solution" confirmed, from the assessment FAQ); practice-site editor template and rule; absence of any practice-site submissions API at endpoint level. Execution Environment and Supported Languages pages have no Java class-name text.
- LeetCode: `class Solution` method model from first-party pages; non-existence of an official submissions API.

Settled on 2026-12-02: Zed `bin\zed.exe` is non-blocking without `--wait` (section 6).

Questions not fully answered:

- 1d LeetCode tests: not applicable, LeetCode is unsupported.
- 2 and 5: first-party pages blocked by Cloudflare or HTTP 403 for automated fetches. A Wayback copy of the Codeforces pages was not used.
