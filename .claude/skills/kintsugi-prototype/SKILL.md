---
name: kintsugi-prototype
description: Prototype a Kintsugi design question in throwaway code, in place of the generic `prototype` skill. Use when the owner wants to see options for a screen, or to push a state model (review ladder, topic level, a screen's reducer) through cases before it is specced, or when a wayfinder ticket is labelled `wayfinder:prototype`.
---

# Prototype

A prototype is **throwaway code that answers one question**. The owner answers it by clicking links. The deliverable is the **verdict**; the code stays on its branch as the verdict's **primary source**, and tickets rebuild the winner test-first.

## Steps

1. **Question.** Write it as one sentence that names what the owner will choose between. Read `GLOSSARY.md`, the ADRs in the area, and the matching part of `docs/plan/`. Check "Decisions you need to make" in `docs/plan/steps.md`: an open decision this prototype touches is part of the question, and its default is where the prototype starts.

   Pick the branch from the question:
   - "What should this look like?" → [UI.md](UI.md).
   - "Does this rule or state model behave right?" → [LOGIC.md](LOGIC.md).

   If it is unclear and the owner is away, a screen means UI and anything in `crates/core` means LOGIC. Say which you assumed.

2. **Workbench.** From the repo root:

   ```bash
   git fetch origin
   git worktree add --no-track -b prototype/<name> .claude/worktrees/prototype-<name> origin/main
   cp -r .claude/skills/kintsugi-prototype/template .claude/worktrees/prototype-<name>/prototype
   pnpm --dir .claude/worktrees/prototype-<name> install --frozen-lockfile
   ```

   When `prototype/<name>` already exists, reopen it: `git worktree add .claude/worktrees/prototype-<name> prototype/<name>`, skip the copy. When the screen under question is on an unmerged `spec/<slug>`, base on that instead of `origin/main`.

   Everything you write stays in that worktree's `prototype/` folder. To change an existing screen, copy it in and edit the copy. Fill in `prototype/prototype.tsx`; `types.ts` documents its shape.

3. **Build** by the branch file.

4. **Serve**, in the background. Port 1420 belongs to the app; a second prototype takes 1431.

   ```bash
   pnpm --dir .claude/worktrees/prototype-<name> exec vite --config prototype/vite.config.js --port 1430 --strictPort
   ```

5. **Check.** Run `pnpm --dir .claude/worktrees/prototype-<name> exec tsc -p prototype`. Then open every variant × dataset URL in a browser, in light and dark. Done when `tsc` passes and every one of them renders with a clean console.

6. **Hand over.** Reply with the question, then one URL per variant, `http://localhost:1430/prototype/?variant=<key>`, each with the one thing that variant bets on. Add URLs for datasets worth a look (`&data=<key>`, `&theme=dark`, `&size=min`, `&size=full`). Then stop: the verdict is the owner's. Expect a mix ("header from B, table from C"); build it as the next variant and hand over again.

   A cloud session's localhost is out of the owner's reach. Commit, push `prototype/<name>`, and put the fetch, worktree, install and serve commands ahead of the URLs.

7. **Capture** the owner's verdict. Do all of it:
   - Commit `prototype/`, run `bash scripts/check-attribution.sh origin/main prototype/<name>`, then `git push -u origin prototype/<name>`. It never gets a PR.
   - Comment on the issue the question came from (commands in `docs/agents/issue-tracker.md`): the question, the verdict and why, what was rejected and why, the branch and commit sha, and the **decision-rich snippet** the branch file names. With no issue, put the same text in the commit message and the reply, for `/to-spec` to pick up.
   - If it answered a decision in `docs/plan/steps.md`, or changed a term, call the Skill tool with `domain-modeling` to record the ADR or the `GLOSSARY.md` edit.
   - Tear down. Stop the process listening on the port first: ending the background task leaves Vite running, and it holds the folder. On Windows: `powershell -NoProfile -Command "Stop-Process -Force -Id (Get-NetTCPConnection -LocalPort 1430 -State Listen).OwningProcess"`. Then `W=.claude/worktrees/prototype-<name>; git -c core.longpaths=true worktree remove "$W" && rm -rf "$W"` in Bash: without the flag git stops halfway on long `node_modules` paths, and with it git reports success but leaves folders behind.

   Done when the branch is on `origin`, the verdict is written where the next skill reads it, and the worktree folder is gone.

## Ground rules

- **Fake backend.** A browser has no Tauri. The host answers `src/lib/api.ts` calls from the chosen dataset through `mockIPC`, so real screens and wrappers run unmodified. A handler returns what the Rust command would, or throws an `ApiError`. State lives in memory.
- **Invented data.** The repo is public: make up every handle, submission and timestamp.
- **Offline.** System fonts and the existing dependencies only; the app's content security policy blocks anything remote.
- **Rough.** `tsc` and a clean console are the whole bar: no tests, no done gate, no abstraction.
- **SQLite or the native window**, when the question is truly about them: run `pnpm tauri dev` in the worktree with `KINTSUGI_DB_PATH` set to an absolute `prototype.db` path inside it. A trial migration applied to `kintsugi-dev.db` locks every other branch out of it.
