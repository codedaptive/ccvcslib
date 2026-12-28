# ADR 0108: tracked entries through active submodules

- Date: 2026-12-28
- Decided by: creator (#5944), on Ting Extract's finding and Designer-Ting #42765; written by Ccvcslib-Designer.

## What changed in the spec
- New section 49: question 101 `tracked_entries_recursive`, question 15's entries with each active submodule's
  gitlink replaced in place by that submodule's own entries, prefixed; paths as stored.
- Which gitlinks recurse is read from `ls-files --recurse-submodules`, so the set is question 4's; states come from
  question 15's run in each repository, since git 2.56 refuses `--recurse-submodules` with `--deleted`.
- Batch row 46.

## Why
- Question 15 answers an active submodule as a bare gitlink, so Extract would walk its folder and take untracked
  files in (creator #5944); question 4 recurses but answers text and no states.

## Not chosen
- Adding recursion to question 15: changes the answer for every existing caller.
- One `ls-files --recurse-submodules --deleted` run: git 2.56 refuses the pair.
- Deciding activeness from `.gitmodules` and configuration ourselves: it could differ from git's and from question 4.
