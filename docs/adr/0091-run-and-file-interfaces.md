# ADR 0091: GitRun's methods, GitFiles' reads and writes, and hidden accessors

- Date: 2026-12-20
- Decided by: Ccvcslib-Designer, taking Coord-lib's picks (#2737, #2741, #2757, #2770, #2773) under the house
  design rule and spec section 38; Kong asked for the record (#2747)

## What changed in the spec
- Section 38 rule 4: `GitRun`'s ten methods in a table with the request fields each ignores; a field not honoured
  is ignored, not refused; non-UTF-8 arguments keep today's answers.
- Rule 4a: `GitFiles` covers writes and the process (home folder, absolute path) as well as reads; the composite
  runs and helpers live in `ccvcslib-questions`.
- Rule 6: a field another layer crate reads stays private behind a hidden read-only accessor.
- Batch 29 row.

## Why
- Wave 2 and the wave 3 preflights found question code using process, file and per-call state that the first
  wording of rules 4 and 4a did not cover. House rule 3 puts each behind an interface; per-call state
  (`locks_left_after`, `armed`) and the program lookup stay with the runner because they are its state.
- Refusing unhonoured fields, or one non-UTF-8 rule, would change answers; section 38 changes none.
- Literal construction of `CallControl` would bypass its builders.

## Not chosen
- The caller passing the home folder in: changes the public API.
- A data-side trait for `CallControl`'s fields: a second surface for the same two reads.
- `locks_left_after` over `GitFiles`: it reads and writes the call's own state, which only the runner holds.
