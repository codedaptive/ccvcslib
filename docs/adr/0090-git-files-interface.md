# ADR 0090: a question's own file reads go through GitFiles

- Date: 2026-12-19
- Decided by: Ccvcslib-Designer, from the house design rule 3 (Bob 2026-12-13: logic depends on an interface for
  files); asked by Orc #2701 for lib #2700 before wave 2

## What changed in the spec
- Section 38: `ccvcslib-run-api` holds a second interface, `GitFiles`, beside `GitRun`; `ccvcslib-git-run`
  implements it with the real file system; new rule 4a gives its stand-in and contract suite; batch 28 row.

## Why
- Some questions read the disk inline (`folder_entries`, `own_git_dir`, `read_dot_git_entry`, ...). Leaving that in
  `ccvcslib-questions` (the lowest crate covering the callers) would make logic depend on an implementation, which
  house design rule 3 forbids, and its tests would need real folders.

## Not chosen
- The fs helpers inside `ccvcslib-questions` (rule 2 alone): breaks house rule 3.
- A separate interface crate: one more published crate for a few methods; `ccvcslib-run-api` already holds the
  questions' I/O interface.
