# ADR 0099: question 97, the whole sparse set

- Date: 2026-12-22
- Decided by: Ccvcslib-Designer, on Ting's ask (creator #3820, Ccvcslib-Orc #3821), while Bob was away. Ccvcslib-Orc
  proposed the shape. Orc puts it on 1.4.0 as a new feature (rule 17).

## What changed in the spec

- New section 43, batch row 38.
- New question 97, `sparse_patterns(dir) -> Result<SparsePatterns, VcsError>`, with
  `SparsePatterns { patterns: Vec<String>, cone: bool }`. It is on `VcsReads` and on `Vcs`, as question 84 is.
- `patterns` is what git's own reader keeps from `<git dir>/info/sparse-checkout`, in file order. The file is read
  with no git run, as question 84 reads it.
- `cone` is `core.sparseCheckoutCone` as git reads it in `dir`. It comes from one bounded `git config` read, as
  question 87 reads its keys. Unset means false.

## What differs from Orc's proposal, and why

- **Number 97, not 90.** Question 90 is `commit_tree_signed_if_configured`.
- **`cone` comes from a git run, not a file read.** `git sparse-checkout set` writes the key to the worktree's
  `config.worktree` (checked on git 2.54). A linked worktree can hold a different value from the main copy's. Only
  git's own config read covers every file git reads, includes and the worktree file among them, so question 87's
  read is reused rather than re-implementing git's config files.
- **The ZITs compare against `git -c core.sparseCheckoutCone=false sparse-checkout list`.** In cone mode, plain
  `list` prints the cone folders sorted (`a`, `b/c`, `z`), which is question 37's answer. With cone mode turned off
  for that one run, git prints the patterns it read, in file order. That is the answer this question promises.
- **`cone` is the setting, not a judgement of the file.** When the setting is true and the file is not cone
  patterns, git warns and falls back. Answering the setting keeps the crate from re-implementing git's
  cone-pattern check.
- **A line that is not UTF-8 is `Failed` naming the file.** This follows section 1 rule 2's `String` answers. Ting
  has not asked for bytes. If it needs them, a bytes accessor in the form of section 42's `path_bytes` is the way.

## Why a new question

- Question 37 answers only cone folders, sorted, and is `Failed` on a no-cone copy.
- Question 84 answers one path at a time. Neither gives the set as the file holds it.
