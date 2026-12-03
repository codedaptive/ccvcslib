# ADR 0053: a new working copy holds the committed bytes

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #698 (Bob away), from the Windows CI work

## What changed in the spec
- Section 2: `make_working_copy_at` checks out with `core.autocrlf=false`, as `copy_repository_at` does; the
  repository's own attributes still apply.
- Section 1, rule 9: "the other questions from 1 to 30 keep their behaviour" now says "as to replace refs and
  grafts", which is all that rule covers.

## Why
- The user's `core.autocrlf` gave a new copy CRLF on Windows where the commit has LF; the charter says the library
  works the same on macOS, Linux and Windows (always true 3).
- Kong read rule 9's last sentence as freezing questions 1-30 in every respect, which would forbid ADR 0052's
  fallback. The sentence sits in the rule on replace refs and grafts and meant only that. ADR 0052 keeps the charter:
  on each system the library names the files git there reads.
