# ADR 0069: the file-kind settings git uses in a folder; question 21 unchanged (v0.6.10)

- Date: 2026-12-09
- Decided by: Bob (creator #1289, not required); spec by Ccvcslib-Designer
- Asked by: Orc-Jin (#27754, #27755), through Ccvcslib-Orc (#1290)

## What changed in the spec
- New question 87, `file_kind_settings`, in `VcsReads` (section 20): the `core.fileMode` and `core.symlinks` that git
  uses in `dir`, from one bounded `git config` read.
- Section 20 records that question 21 stays as it is. Section 12 lists 87; the status table has batch 12.

## Why
- Jin's key takes each file's kind as `git add` records it. Team jin's Kong refused Jin reading config files itself (severity 1;
  runners-req97, Coord-runners #7393, per Orc-Jin #27754).
- The effective value, not a files-only read: Orc suggested reading the local and worktree config files, as
  question 79 reads `objectFormat`. That misses a global or system `core.fileMode=false` and includes, and then Jin's key would record a kind `git add` does not. One bounded read costs one
  spawn per repository; a wrong key costs a wrong proof.
- One run for both keys (`--get-regexp`, `--type=bool`), so git, not the crate, reads `yes`, `off` and `1`.
- Question 21's bytes are pinned so Tensile's runners get the same bytes on every machine. Making them follow
  configuration would change every existing caller's answer. A nested repository is asked with its own folder as
  `dir`, which gives both its settings (87) and its diff (21).
