# ADR 0048: an answer found after the stop is Stopped, except a failed wait

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #619 (Bob away)

## What changed in the spec
- Section 11: the deadline and the handle are checked again when the call has its answer; a stop found then makes
  the answer `Stopped`, whatever it was, except a `Failed` from a failed wait, which stays `Failed` with no locks
  (ADR 0046).

## Why
- The caller set the deadline; an answer it gets after that point is one it said it could not use, and section 11
  already has a stopped caller read the state again. The failed wait is a fault, not a stop (ADR 0046), and
  answering `Stopped` there would contradict it.
