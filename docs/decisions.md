# Decisions

Record every choice the handoff left open, every departure from it, and every new dependency with its reason. Newest entries at the bottom of each section.

## Naming

- App name `kintsugi` instead of the handoff's `cp-tracker`. Chosen by the owner, 2026-11-11: the app will also hold the paper queue and habits, so a CP-only name would narrow.
- Bundle identifier `dev.nash.kintsugi`. It names the app data directory, so changing it later strands the existing database.
- Core package stays `tracker-core` (handoff).

## Machine (setup, 2026-11-11)

- Windows 11 Home Single Language 10.0.26200, AMD64.
- Found: git 2.55.0.windows.3, Node.js 24.20.0 (via nvm4w), npm 11.19.0, corepack 0.35.0, WebView2 157.0.4341.46.
- Installed by the setup agent with owner approval: rustup 1.29.3 (`winget install --id Rustlang.Rustup`), host `x86_64-pc-windows-msvc`; pnpm 12.18.0 (`corepack enable pnpm`).
- Missing at setup: Microsoft C++ Build Tools. Needs admin; left to the owner.
- Installed by the owner, 2026-11-13: Visual Studio Build Tools 2026 (18.12.12405.243), "Desktop development with C++", Windows SDK 10.0.26100.
- Project folder renamed by the owner from `New folder` to `Kintsugi`. No tracked file depends on the folder name.
- `vite.config.ts` ignores `target/` and `crates/` as well as `src-tauri/`: the workspace moved `target/` to the root, and Vite's watcher hit `EBUSY` locks on build output during `tauri dev`.

## Versions

| Tool                             | Version                  | Where pinned                |
| -------------------------------- | ------------------------ | --------------------------- |
| Rust                             | 1.99.1 + rustfmt, clippy | `rust-toolchain.toml`       |
| Node.js                          | 24 (LTS)                 | `.nvmrc`, `engines`         |
| pnpm                             | 12.18.0                  | `packageManager`, `engines` |
| create-tauri-app                 | 4.7.5                    | scaffold only               |
| tauri / tauri-build              | 2.12.5 / 2.7.4           | `Cargo.lock`                |
| @tauri-apps/api, @tauri-apps/cli | 2.12.4                   | `pnpm-lock.yaml`            |
| sqlx                             | 0.9.0                    | `Cargo.lock`                |
| tokio                            | 1.54.1                   | `Cargo.lock`                |
| thiserror                        | 2.0.21                   | `Cargo.lock`                |
| serde                            | 1.0.229                  | `Cargo.lock`                |
| React                            | 19.3.1                   | `pnpm-lock.yaml`            |
| TypeScript                       | 6.0.3                    | `pnpm-lock.yaml`            |
| Vite                             | 8.3.7                    | `pnpm-lock.yaml`            |
| ESLint                           | 10.14.0                  | `pnpm-lock.yaml`            |
| Prettier                         | 3.9.10                   | `pnpm-lock.yaml`            |
| Vitest                           | 5.1.0                    | `pnpm-lock.yaml`            |

## Toolchain

- Tauri 2, not 3: crates.io lists `tauri 3.0.0-alpha.6`, an alpha. The generator's default (`--tauri-version` latest stable) is 2.
- Rust pinned to an exact release (1.99.1), not the moving `stable` channel name, so a new Clippy lint cannot break `-D warnings` without a commit. Bump deliberately.
- `packageManager: pnpm@12.18.0` so corepack and `pnpm/action-setup` use the same pnpm.
- `.gitattributes` forces LF. Windows git checks out CRLF by default, which would fail `prettier --check` and differ from CI.
- pnpm 12 enforces a minimum release age. Prettier 3.10.0 was one day old, so Prettier is 3.9.10; the policy stays on.

## Rust

- Workspace lints: `unsafe_code = "forbid"`, `clippy::unwrap_used` and `clippy::expect_used` denied. `clippy.toml` allows them in tests, matching the rule "no unwrap or expect outside tests".
- Release profile moved from `src-tauri/Cargo.toml` to the workspace root; Cargo ignores profiles in members.
- sqlx features: `default-features = false`, plus `runtime-tokio`, `sqlite`, `migrate`, `macros`. `macros` is there for `sqlx::migrate!`, which embeds migrations in the binary. No TLS feature: no network database.
- Runtime query functions (`sqlx::query`, `query_as`, `query_scalar`), not the compile-time checked macros. The workspace builds without `DATABASE_URL` or `.sqlx` offline metadata. Revisit if the query count grows.
- `tracker_core::Pool` is a re-export of `sqlx::SqlitePool`, so `src-tauri` has no sqlx in its normal dependencies; sqlx is a dev-dependency there, for tests only.
- `src-tauri` dev-dependencies `serde_json` (to check the JSON shape of `CommandError` in tests) and `sqlx` (to build sqlx error values in the `CommandError` mapping tests); neither is in the shipped app.
- In-memory test pool: one connection, never closed, because each SQLite `:memory:` connection is a separate database.
- Startup opens the database in `setup` with `tauri::async_runtime::block_on`. A failure is stored as `DbState::Failed(message)` instead of aborting, so the window opens and the page shows the error.
- `CommandError { kind, message, field? }` is the serialisable error for every command. `kind` is one of the 9 kinds in `src-tauri/src/error.rs`, mirrored by `API_ERROR_KINDS` in `src/lib/api.ts`.
- Database file name: `kintsugi.db` in release builds, `kintsugi-dev.db` in debug builds; `KINTSUGI_DB_PATH` overrides both.

## Schema

- `activity_log.kind` and `payload` are `NOT NULL`; the handoff left nullability open.
- `created_at` defaults to `strftime('%Y-%m-%dT%H:%M:%fZ', 'now')`: ISO 8601 UTC with milliseconds and a `Z`, which JavaScript `Date` parses. SQLite's `CURRENT_TIMESTAMP` has no zone marker.
- MVP: review state has no table. Every read folds all submissions and `owner_actions` in Rust, which is milliseconds for a few thousand rows and can never go stale. The plan's `review_state` cache waits until that is measurably slow.
- MVP: no tags, topics or manual attempts yet. Codeforces tags are parsed but not stored; a later sync refreshes problems in place.

## Tauri permissions

- Removed the scaffold's opener plugin and the unused `serde_json` (`tauri-plugin-opener`, `@tauri-apps/plugin-opener`, `opener:default`). The `health` command needs none of it. Only `core:default` remains.

## Frontend

- Reducer and state machine pattern, owner request 2026-11-11: each screen's logic is a pure reducer over a discriminated-union state, tested without React. Uses React's `useReducer`; no state library (handoff rules them out).
- ESLint `no-restricted-imports` blocks `@tauri-apps/api/core` outside `src/lib/api.ts`.
- `pnpm lint` runs ESLint then `prettier --check`, so the acceptance checks cover frontend formatting. `pnpm format` writes.
- ESLint config: `@eslint/js` recommended, `typescript-eslint` recommended (not type-checked, for speed), `react-hooks` flat recommended, `eslint-config-prettier` last.
- Prettier config: defaults (`{}`).
- Removed scaffold demo screen, CSS, and logos; the page title is "Kintsugi".
- `src/features/health/` holds the health page. It is infrastructure, not tracker domain.
- Design system, owner-approved palette 2026-11-15: plain CSS custom properties in `src/ui/tokens.css`, primitives in `src/ui/<Name>/`. No CSS framework, icon library, or tooltip library; no dependency added. Reference: `docs/design-system.md`.
- Theme colors use `light-dark()` instead of duplicated light and dark blocks: one value per token, and `data-theme` works on any subtree, which the review page needs to show both themes at once. Needs Chromium 123+ (WebView2) or Safari 17.5+ (WebKit).
- System fonts only (Segoe UI Variable, Cascadia Mono, with fallbacks): no font files to ship or license.
- Gold is reserved for the repaired state. Primary actions and focus use a blue accent; Time limit is plum so it never reads as gold.
- Dev-only review page at `?design=1`, in `src/features/design/`, gated on `import.meta.env.DEV`; App.tsx shows a "Design system (dev)" link in development.

## Dependencies added

| Package                                                 | Why                                                                                                                                                                                                                   |
| ------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `sqlx`                                                  | Database access and migrations (handoff)                                                                                                                                                                              |
| `tokio` (dev, core)                                     | Async test runtime (`#[tokio::test]`); the app uses Tauri's Tokio runtime                                                                                                                                             |
| `thiserror`                                             | Core error type (handoff)                                                                                                                                                                                             |
| `serde_json` (core)                                     | Core `Serialization` error wraps `serde_json::Error`                                                                                                                                                                  |
| `serde`                                                 | Serialise `Health` and `CommandError` to the frontend                                                                                                                                                                 |
| `eslint`, `@eslint/js`, `typescript-eslint`, `globals`  | ESLint (handoff)                                                                                                                                                                                                      |
| `eslint-plugin-react-hooks`                             | Enforce hook rules; the reducer pattern leans on `useEffect`                                                                                                                                                          |
| `prettier`, `eslint-config-prettier`                    | Prettier, and keep ESLint from fighting it (handoff)                                                                                                                                                                  |
| `vitest`                                                | Tests (handoff)                                                                                                                                                                                                       |
| `jsdom`                                                 | DOM for component tests                                                                                                                                                                                               |
| `@testing-library/react`, `@testing-library/dom`        | Render components and query by role in tests                                                                                                                                                                          |
| `stylelint` (18.0.0, exact)                             | Fail `pnpm lint` on raw colors outside `src/ui/tokens.css`. Owner-approved 2026-11-26. 18.0.0, not 18.1.0: 18.1.0 was 6 days old                                                                                      |
| `tauri-plugin-log` (2.10.2, Rust only)                  | Log file in the app log dir plus stdout, with rotation. 2.x to match Tauri 2; 3.0 is alpha. No JS package, no capability                                                                                              |
| `log` (src-tauri)                                       | Direct dependency so the shell logs through the same facade the plugin installs                                                                                                                                       |
| `reqwest` 0.13.5 (core)                                 | HTTP client for judge sync. `default-features = false` with `rustls-no-provider`, `gzip`, `http2`, `query`, `system-proxy`                                                                                            |
| `rustls` 0.23.46 (core, `ring` only)                    | TLS provider for reqwest. `ring`, Tauri's own choice, instead of aws-lc, which needs more toolchain on Windows (plan decision 9)                                                                                      |
| `tokio` (core, `time` and `sync`)                       | Rate-limit sleeps and the limiter lock. Already in the tree through sqlx; tests add `test-util` for paused time                                                                                                       |
| `axum` 0.8.9 (core, `http1` and `tokio` only)           | Competitive Companion listener on 127.0.0.1: `POST /` with a body extractor and a 400 reply. Runs on the existing tokio runtime; no default features, so no JSON, form or query extractors                            |
| `tauri-plugin-opener` 2.7.3 (src-tauri, Rust only)      | Opens a problem page in the default browser from `open_problem_page`. Called from Rust with a URL built in core, so no JS package and no capability grant: the webview cannot open URLs                               |
| `tokio` features `net` and `fs` (core)                  | `net` binds the listener socket; `fs` writes Solution folder files without blocking the runtime. `process` starts `javac` and `java` for Local runs, with a kill on the 10 s wall limit                               |
| `tokio` feature `io-util` (core)                        | `AsyncWriteExt` and `AsyncReadExt`: `write_all` in the Solution folder writer, and piping stdin and reading stdout and stderr of `java` in Local runs                                                                  |
| `notify-debouncer-mini` 0.8.0 (core, brings `notify` 9) | Run on save: watches Solution folders for saves of the source file, debounced 300 ms so an editor's write-then-rename counts as one save. The mini debouncer is enough: it reports a path per save and no event kinds |

- Removed `panic = "abort"` from the release profile (plan decision 4): a panic in a background task unwinds instead of killing the app, and the panic hook can log it.

## CI

- One job on `ubuntu-24.04`. System packages are the Debian list from Tauri's prerequisites page, verbatim.
- `rustup toolchain install` reads `rust-toolchain.toml`; no third-party Rust action.
- Actions: `actions/checkout@v7`, `Swatinem/rust-cache@v2`, `pnpm/action-setup@v6`, `actions/setup-node@v7` (`cache: pnpm`). Latest tags on 2026-11-11.
- Runs on every push and pull request, with read-only `contents` permission.
- First step runs actionlint 1.7.12 (download script pinned to the `v1.7.12` tag) on the workflows. It runs in CI because the local download was blocked during setup. It sits inside the `check` job, so branch protection on `main` covers it.
- Cloud sessions get Node 24 from nodejs.org through `scripts/cloud-setup.sh`, because the Limited network level blocks deb.nodesource.com. A cloud-only `SessionStart` hook puts it on `PATH`: the image sets Node 22 first, and a setup script cannot change the session's `PATH`.
- `scripts/check-attribution.sh` runs on pull requests: the owner is sole commit author, and cloud sessions don't load the owner's global rule. It needs full history, hence `fetch-depth: 0`.

## Agent skills

- `.claude/skills/` vendors mattpocock/skills (MIT, pinned in `skills-lock.json`), so cloud sessions get `/retro` and `tdd` from the clone instead of a plugin. Prettier skips the vendored folders, which keep upstream formatting; `orchestrate` is ours and stays checked.
- `kintsugi-prototype` is ours, adapted from the vendored `prototype`, which stays unmodified and pinned in `skills-lock.json`. Prettier checks ours. It serves every variant from one Vite folder with a mocked backend, keeps the code on a `prototype/<name>` branch in a worktree, and ends at the verdict, because tickets build the winner. Port upstream changes by hand.

## Deferred

- End-to-end WebDriver tests (handoff).
