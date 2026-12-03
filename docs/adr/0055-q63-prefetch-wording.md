# ADR 0055: question 63's prefetch, as built

- Date: 2026-12-03
- Decided by: Ccvcslib-Designer, on Coord-lib's question #724 (Bob away)

## What changed in the spec
- Question 63 names its two missing-blob reads (`ls-tree -r`, `cat-file --batch-check`, lazy fetch off; before
  2.44 they may fetch) and its one promisor remote (`extensions.partialclone`, else the first
  `remote.<name>.promisor`).
- Section 1, rule 6: those two reads are the exception to a write's own reads not setting `GIT_NO_LAZY_FETCH`.
- Section 5, rule 3: the prefetch is an unlimited network write.
- Section 7: `fetch --stdin` (2.29) and `fetch.negotiationAlgorithm=noop` (2.37) are under the 2.46.0 write floor.

## Why
- The text now says what lib built (zone/lib 1f56251b) for ADR 0054. One promisor remote, not each in turn as git
  does: a partial clone made by `git clone --filter` has exactly one, and trying more adds a path no caller has.
