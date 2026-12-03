# ADR 0051: a git is working when a thread runs or its cpu time grows

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #686 (Bob away), from Orc's CI run (#680)

## What changed in the spec
- Section 1, rule 7: a git is working when a thread of it is running or ready, or its cpu time (user plus kernel)
  grew since the last look; stuck means neither. Windows reads cpu time only. Where neither can be read, git is
  never taken as stuck and only the total limit applies.

## Why
- On Windows lib read every git as idle and killed busy ones at the stall bound. Cpu time growth is what macOS and
  Linux already counted, and it is the one signal Windows gives cheaply. A git whose state cannot be read is not
  known to wait, so the stall bound must not kill it.
