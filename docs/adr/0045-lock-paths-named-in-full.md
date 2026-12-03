# ADR 0045: the lock paths a stopped git may leave, named in full

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #603 (Bob away)

## What changed in the spec
- Section 11, lock files: the list now says where each lock lives (a per-worktree ref in the worktree's git dir,
  the rest in the common dir), that `commit_index` names `index.lock`, that `packed-refs.lock` is named for every
  ref writer, that a push names its local tracking refs, and that an armed call may make up to four more bounded
  reads to find these paths. These are as lib built them (zone/lib 10c0b77b).
- `config.lock` is named for `make_repository` on a folder that is already a repository.

## Why
- The first group writes down what lib built and the designer checked; each one is a lock git takes there.
- Lib proposed leaving `config.lock` out. A stopped re-init can leave it, and then every config write in that
  repository fails; `locks_left` exists so the caller learns of exactly such a lock. Naming it costs one path.
