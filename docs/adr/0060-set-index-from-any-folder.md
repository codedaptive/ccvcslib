# ADR 0060: set_index still works from any folder of the copy

- Date: 2026-12-03
- Decided by: Ccvcslib-Designer, on Coord-lib's question #834

## What changed in the spec
- Question 61: `dir` may be any folder of the working copy; the skip-worktree marks (ADR 0059) run from the copy's
  top, found with `rev-parse --show-cdup`, and test each file's presence there.

## Why
- `set_index` worked from a sub-folder before ADR 0059; requiring the top would break callers for no gain.
