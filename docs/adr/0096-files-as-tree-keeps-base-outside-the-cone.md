# ADR 0096: outside the cone, files_as_tree keeps base's value at every path base holds

- Date: 2026-12-21
- Decided by: Ccvcslib-Designer, on creator #3401 through Ccvcslib-Orc #3402 (Bob away), taking Wuji's designer's
  ruling

## What changed in the spec
- Question 57: in a partial copy, every entry of `base` outside the cone keeps `base`'s value, on disk or not. A file
  on disk outside the cone is taken only at a path `base` does not hold, and not under a path `base` holds there as
  a file. This replaces ADR 0056's "a file on disk outside the cone is taken as any other".
- New section 41: the rule, the build (`base`'s mode and id written back over the list of `base`'s out-of-cone
  entries, not the index's marks, with `update-index --index-info` after `add --sparse -A`), and the check on git
  2.54. Batch 35.

## Why
- Data loss in Wuji (#16036): in a partial copy, a stale file outside the cone at a path `base` holds was saved over
  `base`'s value. Outside the cone the caller does not work, so a file there says nothing about the caller's change.
  This is the same reasoning ADR 0058 applied to absent files.
- Question 57 is Wuji's question, and how Wuji saves is Wuji's to decide (charter: the library never decides how a
  team uses version control). Wuji's designer ruled.
- ADR 0056 was written to stop new out-of-cone files making the reply `Failed`. That still holds.

## Not chosen
- Taking new files with a second `add --sparse` over `ls-files -o` after a plain `add -A`: the plain add exits 1 on
  any new file outside the cone, so a real failure could not be told from that one.
- Leaving out each of `base`'s out-of-cone paths with an exclude pathspec: one pathspec per entry, unbounded on a
  large tree.
