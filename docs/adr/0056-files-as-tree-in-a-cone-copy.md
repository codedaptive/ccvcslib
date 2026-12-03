# ADR 0056: files_as_tree in a cone working copy

- Date: 2026-12-03
- Decided by: Ccvcslib-Designer, on Designer-Mortar's #746 (Kong's finding krkvqwtt#1)

## What changed in the spec
- Question 57: in a partial copy, `base`'s entries outside the cone that are absent from disk keep `base`'s value;
  a file on disk outside the cone is taken as any other; a path outside the cone never makes the reply `Failed`.
  Built by marking those entries skip-worktree in the temporary index, then `add --sparse -A`. No signature change,
  no version check (`--sparse` is under the 2.46.0 write floor).

## Why
- The spec already promised that paths outside the cone keep `base`'s entries. In a cone copy a new file outside the
  cone made `add -A` exit 1, so the reply was `Failed` and Wuji's save exited 5 where its spec promises 3. Mortar's
  snapshot lane checked the two-step build on git 2.56; plain `--sparse` alone drops the absent entries.
