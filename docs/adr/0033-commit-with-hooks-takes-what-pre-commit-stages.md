# ADR 0033: question 74 commits what pre-commit stages

- Date: 2026-12-02
- Decided by: Bob (through creator, 2026-12-02, item 4: "include in the commit what a pre-commit hook stages, as git does"); the
  spec text by Ccvcslib-Designer.

## What changed in the spec

- Question 74, `commit_with_hooks`: after the hooks, `write-tree` writes the private index as pre-commit left it,
  and that tree is committed. A hook's `git add` is in the commit; an unstaged edit is not; an index the hook left
  unmerged is `Failed`. `HookedCommit` is unchanged.
- New cases to test: a hook that stages a file, one that edits without staging, one that leaves the index unmerged.

## Why

- **Bob's rule for this review:** bring the code up to the promises, never weaken the promise. Question 74 promises
  the commit git makes with its hooks, and `git commit` commits the index as pre-commit left it. ADR 0024 had the
  commit hold `tree` whatever the hook did, which departed from git; this ends that departure.
- **No working folder is touched still:** the hook stages into the private index; `dir`'s index and files are not
  written by the library.
- **Release.** Bob's order of 2026-12-02 ships milestone 4 as v0.5.0, not the v0.4.2 that ADR 0032 named: the review's items change
  the public API.
