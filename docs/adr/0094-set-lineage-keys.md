# ADR 0094: questions that set a branch's recorded parent and the trunk

- Date: 2026-12-20
- Decided by: Ccvcslib-Designer, on Orc-Wuji's ask (#2837, through Orc #2838)

## What changed in the spec
- Section 39: questions 94 `set_branch_parent` and 95 `set_trunk` on `VcsWrites`, local config only, removing an
  emptied section. Batch 32 row.

## Why
- Wuji runs git only through ccvcslib and will record each folder's parent in `branch.<b>.ccvcslibParent`
  (section 39), so the crate needs a write for it.

## Not chosen
- The asked general `set_local_config(dir, key, value)`, `unset_local_config` and
  `remove_local_config_section_if_empty`: a caller-named key can make git run a program (`core.fsmonitor`,
  `core.hooksPath`, aliases), and questions are named for what a tool asks (charter). The two questions cover
  the ask, and the section clean-up is part of the removal.
