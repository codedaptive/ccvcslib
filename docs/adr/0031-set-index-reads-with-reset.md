# ADR 0031: question 61 sets the index with `read-tree --reset`, whatever the files hold

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Designer-Mortar's request (#419, `ccvcslib-q59-q62-q63-2026-11-29.md`, section
  3), found by Wuji's integration run (mortar `crates/folders/tests/folders/index_tree_moves.rs:28`). Part of
  milestone ccvcslib 3.

## What changed in the spec

- Question 61, `set_index`, reads the tree with `read-tree --reset --end-of-options <tree>`, with no `-u`.
- Local edits to the files never stop it, and an unmerged index is set to the tree too.
- In a partial copy, `sparse-checkout reapply` follows, as before.
- Question 74's private index is set as question 61 sets one, so it reads the same way, except in a bare
  repository. There it gets a plain `read-tree --end-of-options <tree>` only, which lib found (#423) and Ccvcslib-Orc
  confirmed (#425): on git 2.56, `--reset` and `-m` each exited 128 in a bare repository with `this operation must
  be run in a work tree`. A fresh private index has no stat data to keep.
- The signature is unchanged.

## Why

- **The question refused its own answer.** It promised the index set to the tree with the files untouched, but lib
  read with `read-tree -m`. A one-tree merge checks the files. Checked on git 2.56, with an unstaged edit to a file
  the tree changes, it refused with `Entry '<p>' not uptodate. Cannot merge.` Wuji sets a folder's index under its
  edits after a resolve, so it stopped there.
- **`--reset`, not Wuji's plain read.** Designer-Mortar offered two answers: a plain `read-tree`, or `-m` falling
  back to the plain read when git refuses. `--reset` does better than either without a second run. Checked on git
  2.56, with the same edit:
  - The plain read set the index but dropped every entry's stat data. Every file was stat-dirty until the next
    refresh, a rehash of the whole working copy.
  - `--reset` set the index, left the edit in the file, and kept the stat data of the entries the tree leaves
    unchanged. Only the edited file was stat-dirty.
  - On an unmerged index, `-m` and `-m -i` refused (`You need to resolve your current index first`), and `--reset`
    set the index to the tree. That is the question's answer: the index becomes the tree.
  - Without `-u`, `--reset` writes no file.
- **Partial copies are unchanged.**
  - `--reset` kept the skip-worktree bit of each entry the tree leaves unchanged.
  - The reapply marked an added path outside the cone, checked in a cone partial copy on git 2.56.
  - No file was written: an added path inside the cone stays absent on disk, as "files untouched" says.
- **Behaviour only:** the question now answers where it refused.
