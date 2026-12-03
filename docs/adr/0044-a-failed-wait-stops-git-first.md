# ADR 0044: a failed wait stops git before its slot is freed

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #601 (Bob away)

## What changed in the spec
- Section 6, item 1: when the wait for git fails, the slot is freed only after git is stopped. An armed call stops
  git's group as section 11 does; an unarmed call kills git itself. The call answers `Failed`.

## Why
- Lib proposed freeing an unarmed call's slot at once. After a failed wait git may still run, and section 6 says the
  cap always holds: no git the library starts runs without a slot. Killing git first keeps that true at the cost of
  one kill on a path that is already an error.
