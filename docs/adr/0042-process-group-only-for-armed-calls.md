# ADR 0042: only an armed call's git gets its own process group

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #594 (Bob away)

## What changed in the spec
- Section 11: the group of its own (process group, or job object on Windows) is given to each git of a call with a
  deadline or a cancel handle, not to every git. A git started under a hook, which inherits the slot token, stays
  in its parent's group. A git of a call with neither starts as before.

## Why
- A call with neither a deadline nor a cancel handle is never stopped, so a group of its own buys nothing.
- A hook's git in a group of its own would escape its parent's stop and keep running on a freed slot, the very
  overrun ADR 0041 closed.
