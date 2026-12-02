# Logic prototype

A pure model in TypeScript behind a page of buttons, so the owner can push it through cases that look fine on paper. Each scenario has its own URL.

## Build

1. **Model.** `prototype/model.ts`: no React, no DOM, no clock. Two shapes, by where the logic will live:
   - **Domain rule** (`crates/core`): `fold(facts, rules, now, utcOffsetSecs) => state`. Kintsugi stores facts (submissions and owner actions) and derives the rest, so the model recomputes from the whole list every time. Keep it portable to Rust: discriminated unions for enums, integer unix seconds for time, exhaustive `switch`. The area's appendix in `docs/plan/` has types and transitions; start there and note where you depart.
   - **Screen machine** (`src/features/`): `(state, event) => state` over a discriminated union, like `src/features/health/healthMachine.ts`.

2. **Rules are knobs.** Every open decision and threshold (wrong submissions before an attempt counts as failed, the ladder, the daily cap) is a field on `rules` and a control on the page, set to the plan's default. Changing a knob replays the same facts, so the owner sees what the rule decides.

3. **Scenarios.** Each is a key in `variants`, rendering one shared page with its own starting facts. `datasets` is `{ none: {} }`. Cover at least:
   - the ordinary path;
   - the boundary: one second or one submission either side of a threshold;
   - an action that should be refused or ignored;
   - two rules pulling against each other (an editorial flag added after the repair).

   Prefer cases whose answer you cannot call in advance.

4. **Page**, top to bottom:
   - What the scenario sets up and what to watch for, in `GLOSSARY.md` words.
   - The current state as labelled fields, marking what the last step changed, with the reason ("Broken: 2 wrong submissions before the AC"). The owner judges the reasoning as much as the result.
   - The knobs.
   - For a domain rule, the clock: `now`, with +1 hour, +1 day, and jump to the next due time.
   - The scenario's steps as buttons in order, then every other action for free play, then Reset.
   - The list of facts or events so far, each removable. Removing one replays the rest.

## Decision-rich snippet

The state union, the transition table as the owner left it, the final `rules` values, and each scenario as `facts → expected state`. The scenarios become the ticket's test cases.
