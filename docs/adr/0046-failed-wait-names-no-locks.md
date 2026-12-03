# ADR 0046: a failed wait names no locks

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #605 (Bob away)

## What changed in the spec
- Section 11, lock files: a git killed after its wait failed (section 6, item 1; ADR 0044) answers `Failed` and
  names no locks.

## Why
- Answering `Stopped` would tell a caller it was stopped when it set no deadline and cancelled nothing.
- The failed wait is a system fault and rare; the caller that gets `Failed` reads the state again, and a lock left
  behind shows in the next write's own error, which names the lock file.
