# ADR 0035: no read floor for `GIT_NO_LAZY_FETCH`

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question of 2026-12-02.

## What changed in the spec

- Section 1, rule 6: git before 2.44 ignores `GIT_NO_LAZY_FETCH`, so a read in a partial clone there may still fetch;
  no read floor is added. A write's own reads do not set the variable; `release_tags` may or may not.

## Why

- Reads have no version floor (the 2.46.0 floor is for writes, section 7). A floor for this one variable would make
  every read refuse on git below 2.44 for every caller, most of which never use a partial clone.- `release_tags` runs `ls-remote`, which reads no stored object, so the variable changes nothing there.
