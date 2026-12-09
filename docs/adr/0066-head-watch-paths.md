# ADR 0066: the paths whose change means HEAD moved (v0.6.8)

- Date: 2026-12-08
- Decided by: Bob (creator #1192, approved 2026-12-08); spec by Ccvcslib-Designer
- Asked by: Ting for Tessera's Done 9 (tessera #27608), through Ccvcslib-Orc (#1194)

## What changed in the spec
- New question 86, `head_watch_paths`, in `VcsReads`, files only (section 18).
- Section 12 lists it; the status table has batch 10.

## Why
- Tessera watches for HEAD moving without running git. The answer has to name every path whose change can mean HEAD
  moved, and they live in places only git's file layout tells: a linked worktree's own HEAD, the common dir's refs.
- The ask named existing files only. That misses a commit on a branch held only in packed-refs: git writes a new
  loose file and packed-refs keeps its bytes (checked on git 2.56). An unborn branch is the same case. So where the
  loose file is missing, the nearest existing folder above it is given; a folder watch sees the file appear.
- Reftable: answered, not `Unavailable`. HEAD is a stub there and every ref update rewrites `tables.list`, which is a
  plain file to watch; a linked worktree has its own stack. Refusing would leave Tessera with no answer for a layout
  that is easy to give.
- A symbolic ref beyond HEAD's own target is not followed: one level is what git itself writes for HEAD, and chains
  are rare. A `dir` with no `.git` is `Failed`, as question 84's is.
- The `.git` entry is read through question 82's rules, so a worktree's files are found the same way everywhere.
