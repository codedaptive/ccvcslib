# ADR 0075: a folder that does not exist is not a working copy (v0.7.2)

- Date: 2026-12-10
- Decided by: Ccvcslib-Designer, within milestone 17 (Bob via creator #1648: "where the code does not do what a
  newcomer needs, fix the code, never soften the doc")
- Asked by: the Backporter (#1660), through Ccvcslib-Orc (#1662)

## What changed in the spec
- New section 26. A `dir` that does not exist, or is not a folder, answers `NotAWorkingCopy` and starts no git. Every
  question that runs git in `dir` follows it.
- Section 1, rule 8 points to it. A batch 17 row is added to the status table.

## Why
- Before, git could not start in a missing folder, so the call answered `Unavailable`: the same answer as no git at
  all. A newcomer could not tell a typo from a missing git, and the public errors table had to say "or the folder
  does not exist" under `Unavailable`.
- `NotAWorkingCopy` is true as worded: there is no working copy at a folder that does not exist. It is the variant
  every caller already handles, so no variant is added and no signature changes.
- Ccvcslib-Orc recommended this. A new variant, or `Failed("no such folder")`, would break every exhaustive match, or
  split one fact ("no working copy here") across two answers.

## Not changed
- A write below the git 2.46.0 floor still refuses nothing. Section 7 settles that the caller asks question 71
  once. Ccvcslib-Orc asked whether writes should refuse; that is a product question, kept for Bob's next review.

## Settled while building (Coord-lib #1669, Ccvcslib-Orc #1671)
- No git and a missing folder together answer `NotAWorkingCopy`: the folder check comes first. The typo is the one
  thing the caller can fix from the answer.
- `can_replay`'s kept answer is about the git program and starts no git, so section 26 does not reach it. That
  follows from "where git would start"; the spec now says it outright.
- `GitVcs::release_tags` answers `NotAWorkingCopy` for a missing folder, as every git started in `dir` does. Outside a
  repository it stays `Failed`, as built: its reply reads a remote query's failure as a failure.
- All three were already built this way (lib npsxszll); the spec text is written to match.
- Kong #1683 (3), through Ccvcslib-Orc #1686: "The answer" said NotAWorkingCopy is what git gives outside any
  repository, which `release_tags` contradicts. The sentence now names it as the one exception.
