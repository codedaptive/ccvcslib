# ADR 0030: question 62 checks before it moves; questions 59 and 63 take a path starting with `-`

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Designer-Mortar's request (#407, `ccvcslib-q59-q62-q63-2026-11-29.md`), found
  when gitio moved onto v0.4.0. The milestone (ccvcslib 3) was set by the designer's call while Bob is away, for him
  to confirm.

## What changed in the spec

- **Question 62, `move_working_copy`:** three runs where there was one.
  - First the refresh, `update-index -q --unmerged --refresh`.
  - Then the check, a dry run with the partial settings off: `read-tree --no-sparse-checkout -n -m -u`.
  - Then the move, only when the check finds nothing in the way.
  - The spec names what is in the way: an untracked, not ignored file at a path the move adds, in the cone or out.
    An ignored file is written over.
- **Questions 59 and 63:** a path starting with `-` is taken as it is.
  - Section 1, rule 4 names both beside question 46.
  - Question 59's Unusable is now an empty path or one holding a NUL.
  - Question 63 still fails an empty path and one holding a NUL.
- The signatures are unchanged.

## Why

- **Question 62 lost work.** Its answer promised `Refused` with nothing changed when a local file is in the way.
  Checked on git 2.56, in a partial copy whose cone holds `a`, with an untracked `a/new.txt` at a path the move adds:
  - `read-tree -m -u` printed `error: Path 'a/new.txt' already present; will not overwrite with sparse update.`
  - It then exited 0 and wrote over the file.
  - The dry run with `--no-sparse-checkout` exited 128, naming the file in the shape question 62 already reads.
- **The refresh** keeps a file that was only touched from being taken for a local edit. Without it, both the check
  and the move exited 128 with `Entry '<p>' not uptodate`. After it, the check passed. The refresh writes only the
  index's stat data, as `git status` does, so a refusal still changes nothing a caller can see.
- **Outside the cone** the move would leave an untracked file alone, but the check refuses it. That is Wuji's answer
  today, and the safer one: the file sits where the index now names another, and a later fill (question 65) would
  write over it.
- **Two cases are left as git has them:**
  - An ignored file at a path the move adds: the check passed and the move wrote over it.
  - A path outside the cone that the move changes, with no file on disk: the check passed.
- **Questions 59 and 63** get the folder's own paths from Wuji's join, commit-files, path saves and resolve, so a
  file named `-x` stopped them. Rule 4 refuses a leading `-` so that a caller's value never reaches git as an option.
  These paths never can, checked on git 2.56:
  - Question 59 reads paths with `ls-tree` after `--` with `GIT_LITERAL_PATHSPECS=1`, and writes them on stdin to
    `update-index -z --index-info`. Both took `-x` and `a/-y` as paths.
  - Question 63 lists paths with `ls-tree` and writes them with `restore --overlay`, both after `--` with
    `GIT_LITERAL_PATHSPECS=1`. It wrote `-x` and `a/-y` to the files and the index as the tree has them.
- **The narrowing stays per question.** Every other question that refuses a leading `-` keeps refusing it.
  Designer-Mortar says the rest name what Mortar or the team chose.
- **Paths that are not UTF-8** were not asked for. Mortar accepts the refusal.
- **Behaviour only:**
  - Question 62 now refuses a move that lost a file before.
  - Questions 59 and 63 now answer for paths they refused.
