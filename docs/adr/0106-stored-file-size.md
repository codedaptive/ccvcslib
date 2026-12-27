# ADR 0106: a stored file's size by revision and path

- Date: 2026-12-26
- Decided by: Ccvcslib-Designer, on Ting's ask (store vqnxklzt#8) through creator #5765 and Ccvcslib-Orc #5766, which
  authorized the work for 1.6.0; the shape set by Ting's confirmed use (creator #5773 and #5826).

## What changed in the spec
- New section 47: question 99 `stored_file_size`, one `cat-file --batch-check -Z` with `<revision>:<path>` on stdin.
- On a `missing` record it runs question 46's `ls-tree` to tell an absent blob in a partial clone (`Failed`) from an
  absent path (`None`): git prints the same record for both (Coord-lib #5790). A found file costs one run.
- A path with a `.` or `..` segment is `Failed("not a usable tree path")` before git runs, in question 99 and in
  question 46, which before took it to git and got exit 128: git resolves `<revision>:../x` against `dir`, not the
  tree's root, and no tree entry can hold such a segment (Kong's check, Coord-lib #5846).
- Convention 4 names question 99 among the paths taken as they are. Batch row 44.

## Why
- Ting's `RevisionFileSource` holds a revision and a path with no walk behind them, and needs the size without
  reading the file.
- The object name goes on stdin with `-Z`, so any path a tree can hold, a newline or non-UTF-8 bytes included, reaches
  git as it is.

## Not chosen
- A question for the file's bytes (a stream, a range, or a copy into a file the caller names): Ting reads bytes with
  question 17 only below its own size limit, so it needs none (Ting Store #40382, creator #5826). A callback or a
  `Read` handle would also break charter always-true 2 (Kong #5802).
- Sizes by a batch of ids, and a range from an offset: Ting's first proposal (creator #5765). Its confirmed use reads
  one file by revision and path (creator #5773).
- Going through question 46 for the id first on every call: two runs where one does for a found file.
