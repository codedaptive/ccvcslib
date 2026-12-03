# ADR 0059: set_index marks skip-worktree only where the file is absent

- Date: 2026-12-03
- Decided by: Ccvcslib-Designer, on Designer-Mortar's #830

## What changed in the spec
- Question 61: in a partial copy, after the read, each entry outside the cone whose file is absent from disk is
  marked skip-worktree; one whose file is on disk is not. `sparse-checkout reapply` is no longer used.
- Question 74's private index sets the same marks, so both work one way.

## Why
- q61 promises "files untouched", but the reapply deletes an out-of-cone file the index now tracks (git 2.56,
  Mortar's probe). Wuji meets it on every save of a named out-of-cone path: the saved file vanished. Git's own
  sparse code clears the bit for a present file; marking only the absent ones matches it and writes no file.
