# ADR 0036: the slot token when a git holds an in-process place

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question of 2026-12-02.

## What changed in the spec

- Section 6.5: a git holding an in-process place gets `CCVCSLIB_GIT_SLOT=in-process`; a process that finds it holds
  one in-process place per git. A token naming a file outside the user's slot folder also gives one place.

## Why

- Coord-lib proposed no token there, so the hook's questions would take a slot file `slot-0` .. `slot-<N-1>` or a process limit of N in-process places of their own.
  That lets a hook's process start up to N gits while its parent git counts as one, an overrun section 6 exists to
  prevent. One place per nested process keeps the parent's share at one git per depth, as a nested lock file does,
  and it waits on nothing the parent holds, so there is no deadlock.
