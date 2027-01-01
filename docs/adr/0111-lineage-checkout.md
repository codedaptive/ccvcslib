---
version: v0.1
---
# ADR 0111: Read the lineage checkout from repository metadata

- Date: 2027-01-01
- Decided by: Ccvcslib-Designer for Ting #47067, on the consumer evidence relayed by creator #6552 and
  Ccvcslib-Orc #6575.

## What changed in the spec

Section 39 specifies how `lineage` and `lineage_watch_paths` identify the working copy's `HEAD`. They read the
branch and revision from the same state of that copy, using repository metadata without running `git status` or
scanning or refreshing tracked files. Neither public call changes. Question 35 and dirty checks are unchanged.

## Why

Ting traced 51 status calls that scanned 1,981,044 held entries (creator #6523). Ting #47349, #47352 and #47353
identified the two lineage calls, not a caller asking only for a branch. Both reach `git_lineage_checked_out`.
A separate branch method would not help either call. Independent reads could pair a branch with a commit from a
different checkout state.

A detached `HEAD` still identifies a commit. An unborn branch has a name but no commit, so `lineage` returns
`Failed("no commit")` while `lineage_watch_paths` can still watch for the first commit. A checkout error is not
evidence of detachment or of a folder outside a repository.
