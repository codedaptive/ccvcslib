---
version: v0.1
---
# ADR 0112: Read checkout metadata for lineage and its watch paths

- Date: 2027-01-01
- Decided by: Ccvcslib-Designer on creator #6552 and Ccvcslib-Orc #6556 for Ting #47067.
- Supersedes [ADR 0111](0111-checked-out-branch.md).

## What changed in the spec

Section 39 now requires questions 93 and 93b to obtain the working copy's branch and revision together from
repository metadata without refreshing tracked files. The proposed question 35a is withdrawn. Question 35 and
working-copy change checks are unchanged.

## Why

Ting #47349, #47352 and #47353 identified no branch-only callers. The expensive status calls came through
`lineage` and `lineage_watch_paths`, which share `git_lineage_checked_out`. Adding a branch accessor would not
change that path. Reading the ref and revision independently could pair a branch with the wrong commit.

An unborn branch has no commit to put in a layer, but its first commit still needs to trigger a watch. The
missing-commit error belongs to lineage construction, not to the shared checkout read. Neither public call changes.
