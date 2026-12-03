# ADR 0049: the locks pack_store and make_empty_working_copy name

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #621 (Bob away)

## What changed in the spec
- Section 11, lock files: `pack_store` names `packed-refs.lock`; the loose refs its gc deletes while packing are not
  named. `make_empty_working_copy` names the new worktree's `HEAD` lock (common dir, `worktrees/<name>/`) and its
  branch's. As lib built them (zone/lib d4259c26).

## Why
- Packing changes no ref's value, so it is not "a ref it moves or creates", and which loose refs it touches cannot
  be known before the run without listing every ref.
