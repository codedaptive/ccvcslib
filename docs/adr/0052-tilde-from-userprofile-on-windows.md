# ADR 0052: on Windows, ~ falls back to USERPROFILE

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #694 (Bob away), from the Windows CI work

## What changed in the spec
- Section 2: `ignore_rule_files` expands a leading `~` from `HOME`, and on Windows from `USERPROFILE` when `HOME` is
  unset. With neither, `~` is kept as written.

## Why
- Git for Windows takes `USERPROFILE` when `HOME` is unset, so without the fallback the library would name a file
  git never reads. Other systems keep `HOME` only, as git does there.
