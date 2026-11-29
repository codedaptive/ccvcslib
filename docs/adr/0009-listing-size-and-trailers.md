# ADR 0009: question 51's listings, and trailers without configuration

- Date: 2026-11-28
- Decided by: Ccvcslib-Designer, on lib's wuji-4 preflight through Ccvcslib-Orc (#120).

## What changed in the spec

- Question 51 (`listing_size`): `LogWithPatches` is a range, `{ base, tip, paths }` (`log -p base..tip`), not one
  revision. Written in: a character is each byte that is not a UTF-8 continuation byte; `DiffToWorkingCopy` is
  against the checked-out revision, staged and unstaged together; `Status` is the long form; every listing has no
  pager, no colour and no external diff, and the rest of the user's configuration applies.
- Questions 48 and 60 (trailers read and added) read no configuration at all.

## Why

- The singular `revision` was an error in batch 1: Wuji counts `log -p <base>..<tip>` (mortar
  `cli/src/overlap/overlap_queries.rs`, `cli/src/would_merge/would_merge_queries.rs`). A log from one revision
  would count the whole history behind it. Wuji's one base given as a branch is resolved to its id with question
  31, so section 1.3 holds.
- Question 51's count stands for what plain git would print for the user, so the user's configuration shapes it;
  only the pager, colour and an external diff program are kept out, since none of them is what git prints.
- Trailers are Wuji's own records in commit messages; a user's or repository's trailer settings must not change
  how they are read or written. 60 follows 48 so the two agree.
