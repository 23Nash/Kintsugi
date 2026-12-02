# Solve problems in the owner's own editor, with tests from Competitive Companion

On 2026-12-02 the owner, a beginner, decided Kintsugi should do more than track submissions. It should also suggest problems and make solving them on the desktop fast. The owner writes Java in Zed, their own editor, and submits on the judge's website. Kintsugi fetches the problem's tests, runs them locally, and learns the verdict from sync. The app has no built-in editor, scrapes no problem statements, and never submits for the owner.

## Decision

- **Tests come from the Competitive Companion browser extension.** The owner opens the problem page and clicks the extension. The extension sends the problem's name, URL, limits and sample tests to a listener on localhost. It does not send the statement, so the owner reads it on the website. Scraping judge pages was rejected because of the Terms of Service risk and because it breaks easily (`docs/plan/sync.md`). The extension's data format, ports and supported sites are in [practice-flow-facts.md](../research/practice-flow-facts.md).
- **One solution folder per problem**, under `Documents\Kintsugi Solutions\<judge>\<problem>\`. Example: `codeforces\1950C\`. The folder holds `Main.java`, written from a template the first time, plus `1.in`, `1.out` and the other sample tests. The database stores the folder path. The files are the owner's, so the app never deletes them.
- **The Java template** has `public class Main`, a `BufferedReader` with a `StringTokenizer`, and a `PrintWriter`. Codeforces runs Java 21, and the JDK installed here is 25, so local runs compile with `javac --release 21`. A Java 22 feature then fails on the owner's machine instead of at the judge.
- **The app opens the folder in Zed** by spawning Zed's CLI, `bin\zed.exe <folder> <folder>\Main.java`, from Rust. There is no editor plugin.
- **Local runs.** When `Main.java` is saved, the app compiles it once with `javac`, then runs every `N.in` in the folder with `java -cp`, including tests the owner added. This takes about 190 ms per test, against about 820 ms for `java Main.java`, which compiles again on every launch. It compares each output with `N.out` token by token, so extra spaces and line breaks don't matter, the way judges compare output. Pass or fail shows in the app.
- **Only judge verdicts change a problem's state.** A local run never makes a problem Broken, Repaired or Mastered. The owner submits on the website, and the next sync brings the verdict.
- **Suggestions.** After the due reviews, Today suggests Codeforces problems rated 800 to 1000 that the owner has not solved, most solved first.
- **Starting a suggested problem.** The app opens the problem page in the browser. The owner clicks the extension, and the app creates the folder and opens Zed.
- **Other judges.** Codeforces is first, because its verdicts sync. HackerRank problems go through the same flow but are practice only: they get a folder and local runs, and no state until a connector syncs their verdicts. Its Java template names the class `Solution`, which HackerRank requires. LeetCode has the owner fill in a method of `class Solution` instead of reading input and printing output, and Competitive Companion refuses to support it (issue #245). So LeetCode needs its own template, runner and source of tests. It comes later, as its own step. Syncing LeetCode history stays out of scope, for the reasons in `docs/plan/sync.md`.

## Defaults chosen for the spec

These details had no discussion. They are provisional, in the same way as ADR 0003.

- The owner can change the solutions root in Settings.
- The listener binds to `127.0.0.1` only, on port 1327, one of the ports the extension sends to without setup. The owner can change the port in Settings. It answers within the extension's 500 ms timeout.
- The extension shows no error when nothing is listening, so the app shows whether its listener is running.
- A run that takes longer than the problem's time limit is still shown and marked "slow", not failed. The owner's computer is not the judge's. The app stops a run after 10 seconds.
- Today shows up to 3 suggestions. The daily review cap does not count them.

## Consequences

- This answers plan decision 12 ("Open on judge"). The app opens judge pages in the browser instead of copying the URL, which needs Tauri's opener plugin.
- These are new dependencies, each needing a line in `docs/decisions.md`: a local HTTP listener, a file watcher, and the opener plugin.
- The owner must install Competitive Companion and a JDK. JDK 25 is installed. Settings should say when either one is missing.
- Running the owner's code is safe only because the owner wrote it. The runner sets a time limit but no sandbox.
