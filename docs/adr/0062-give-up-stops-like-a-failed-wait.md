# ADR 0062: a bounded give-up stops git as a failed wait does; a hook's git is stopped alone

- Date: 2026-12-07
- Decided by: Ccvcslib-Designer, on Kong's question about `wait_bounded` (filed 2026-12-02) and Coord-lib's follow-up
  (2026-12-07), with Ccvcslib-Orc's recommendation

## What changed in the spec
- Section 1, rule 7: a git given up on at the stuck or total limit is stopped as a failed wait is (section 6, item 1),
  before its slot is freed: for a call with a deadline or a cancel handle, with its group, as section 11 stops it; for
  a call with neither, git itself, killed.
- Section 11: a git started under a hook (it inherits the slot token) has no group of its own, so its own call's stop,
  give-up or failed wait stops that git alone, never its parent's group.

## Why
- A give-up used to kill git alone, even when git ran in a group of its own. The processes it had started (its hooks
  and their gits) could then keep running after the slot was freed, past the cap that section 6 says always holds.
  A failed wait already stopped the whole group, and a give-up now does the same.
- A hook's git shares its parent's group. Stopping that group would stop the parent git, which is waiting on the hook
  and is not part of the call being stopped.
