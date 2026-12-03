# ADR 0043: when a slot is freed

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #598 (Bob away)

## What changed in the spec
- Section 6, item 1: "until it is waited for, killed or its output fully read" is replaced. A call with neither a
  deadline nor a cancel handle frees its slot when git is waited for. A call with either frees it when its readers
  of git's output end or its stop finishes.

## Why
- A hook can leave a child holding git's output pipe after git exits. If an unarmed call waited for that pipe, N
  such calls would hold every slot with no git running, and nothing could ever end them.
- An armed call's wait is bounded by its deadline or its caller's handle, and keeping the slot until the stop ends
  means no git under that stop runs on a freed slot (section 11).
