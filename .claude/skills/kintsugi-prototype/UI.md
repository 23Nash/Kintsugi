# UI prototype

Several **structurally different** versions of one screen, each behind its own URL.

## Build

1. **Read** `docs/design-system.md`, then the screen's parts of `docs/plan/frontend.md`: layout sketch, state machine, keys, accessibility.

2. **Datasets.** Write these before any variant, typed by `src/lib/api.ts`. For a command that does not exist yet, declare its type in `prototype/` from section 4 of `docs/plan/frontend.md`.
   - `busy`: the owner a year in. Scale it to the screen (a list gets 200+ rows) and include the awkward rows: very long problem names, no rating, no topics, every verdict, Codeforces and AtCoder IDs, every problem state in `GLOSSARY.md`.
   - `fresh`: first launch, nothing synced.
   - `loading`: a promise that never resolves.
   - `failed`: throws an `ApiError`.
   - One more per state only this screen has (nothing due today, a sync running).

3. **Variants.** Three by default, five at most. When the screen exists already, variant A is the screen as it is today. Before coding, write one line for each: its layout, what it puts first, its primary action. That line is the variant's **bet**. Two variants with the same bet are one variant; replace one with a bet the other rejects. Color, copy and spacing are tweaks, not bets.

   Hold each to:
   - The real shell around it: copy `src/features/shell/AppShell.tsx` in and swap the screen.
   - Designed for the app's default window, the size the frame opens at. It also holds at `size=min` and `size=full`.
   - Existing primitives and tokens. Build a missing one inside `prototype/` and name it in the snippet.
   - The gold and status rules in `docs/design-system.md`.
   - The keyboard contract in section 7 of `docs/plan/frontend.md`. The host takes only `[` and `]`.

   Variants share datasets and primitives, and nothing above them: each is free to throw out the layout.

## Decision-rich snippet

The winning screen's regions in order, what comes first and why, its state union, and the primitives, tokens or icons it needs that do not exist yet.
