# ADR 0095: question 13's entries carry their size

- Date: 2026-12-20
- Decided by: Ccvcslib-Designer, on Designer-Ting's ask (#2848, through Orc #2849)

## What changed in the spec
- New section 40: `RevisionEntry::size()`, filled by `files_at_revision` from `git ls-tree -r -l -z`. Batch 33 row.

## Why
- Ting needs sizes before it loads contents: one 500 MB blob costs about 1 GB while loaded.
- A field read through an accessor adds nothing a caller can break: `RevisionEntry` could never be built by literal
  outside the crate.

## Not chosen
- `#[non_exhaustive]`: not needed, since the struct already cannot be built by literal.
- A second question for sizes: a second run over the same tree.
