# ADR 0073: rules 6 and 9 cover questions 1 to 30; the git 2.46.0 floor checked by a run (v0.7.0)

- Date: 2026-12-09
- Decided by: Bob (creator #1470, on the designer's review list #28528); spec by Ccvcslib-Designer

## What changed in the spec
- Section 1, rule 9: every question from 1 to 30 reads what is stored: no replace refs, no grafts, `GIT_ADVICE=0`.
  Before, only 1, 2 and 14 did. Questions 51 and 74's hook runs are still the exceptions.
- Section 1, rule 6: the text names questions 1 to 30.
- New section 24 holds the tests and the floor runs. The status table has batch 16.
- Confirmed as they stand: the charter's hooks line covering every operation (ADR 0006), q60 reading no config, and
  q51 as a range `base..tip` (ADR 0009).

## Why
- In November, rule 9 was kept to Wuji's three questions because widening it changes answers Tensile, Tao and Jin
  get. Kong and Ccvcslib-Orc recommended every question. Bob ruled to widen it, so every question reads one
  history. The change shows only in a repository with a replace ref or graft. The asking teams are told at the tag.
- Rule 6: lib had already fixed q3, q18, q21 and q28 as bugs, and a read that rewrites the index can fail a writer
  beside it. The text now says what the code does.
- Floor: `GIT_ADVICE` (ADR 0019) and `read-tree --no-sparse-checkout` (q62) were believed to work on 2.46.0, but no
  one had run them there. Bob ruled to run them.

## Settled while building (Ccvcslib-Orc #1486, Coord-lib #1485)
- Rule 6 has one exception. Question 2 diffs on its own private copy of the index and relies on git's refresh of
  that copy. With `-c diff.autoRefreshIndex=false`, four existing ZITs listed a file touched with no change as
  changed. Rule 6 protects the caller's index, which that copy is not, so question 2's private diffs keep the
  refresh. This needs no extra git run, and the answers are unchanged. An explicit `update-index --refresh` on the
  copy (Kong's alternative) would add a run for the same result.
- Graft tests are written only for questions 1, 2 and 9, which walk parents. A graft cannot change a read of a tree
  alone. Replace-ref tests stay for every question that reads history.
