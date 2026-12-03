# ADR 0054: write_paths_from fetches missing blobs before it restores

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #721 (Bob away), from Orc's CI diagnosis (#720)

## What changed in the spec
- Question 63: in a partial clone, the question finds the named paths' missing blobs with lazy fetch off, fetches
  exactly those from the promisor remote in its own git run (no ref moved, no `FETCH_HEAD`), then restores. A failed
  fetch is `Failed` and nothing is written. Same on every system.

## Why
- On Git for Windows 2.56.1, `git restore --overlay --source` lazily fetches the blob, then starts a second fetch
  and fails with "unable to read sha1 file"; plain git outside the library fails the same way
  (Ccvcslib-Orc's `ci-47045898715-lazy-fetch-diagnosis.txt`). A Windows-only gate would break the promise that the
  question works where a blob is missing locally. One path on every system is one behaviour to test.
