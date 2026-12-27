# ADR 0106: a stored file's size by revision and path

- Date: 2026-12-26
- Decided by: Ccvcslib-Designer, on Ting's ask (store vqnxklzt#8) through creator #5765 and Ccvcslib-Orc #5766, which
  authorized the work for 1.6.0; the shape set by Ting's confirmed use (creator #5773); the bytes held by Ccvcslib-Orc
  #5811.

## What changed in the spec
- New section 47: question 99 `stored_file_size`, one `cat-file --batch-check -Z` with `<revision>:<path>` on stdin.
- On a `missing` record it runs question 46's `ls-tree` to tell an absent blob in a partial clone (`Failed`) from an
  absent path (`None`): git prints the same record for both (Coord-lib #5790). A found file costs one run.
- Question 100, the file's bytes, is held in section 47 until Ting answers (creator #5807).
- Convention 4 names question 99 among the paths taken as they are. Batch row 44.

## Why
- Ting's `RevisionFileSource` holds a revision and a path with no walk behind them, and needs the size without
  reading the file.
- The object name goes on stdin with `-Z`, so any path a tree can hold, a newline or non-UTF-8 bytes included, reaches
  git as it is.

## Not chosen
- For the bytes, a callback handed each chunk, or a `Read` handle: neither is a plain value, so charter always-true 2
  rules both out (Kong #5802).
- Sizes by a batch of ids, and a range from an offset: Ting's first proposal (creator #5765). Its confirmed use reads
  one file by revision and path (creator #5773).
- Going through question 46 for the id first on every call: two runs where one does for a found file.
