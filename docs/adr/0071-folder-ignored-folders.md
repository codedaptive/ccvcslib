# ADR 0071: the folders a folder's own `.gitignore` files keep out (v0.6.12)

- Date: 2026-12-09
- Decided by: Bob (creator #1360, not required); spec by Ccvcslib-Designer
- Asked by: Orc-Jin (#27863, rnuxsxyy#5), through Ccvcslib-Orc (#1361)

## What changed in the spec
- New question 89, `folder_ignored_folders`, in `VcsReads` (section 22): the topmost folders under `dir` that `dir`'s
  own `.gitignore` files keep out, nested repositories judged as folders. No git run.
- Section 12 lists it; the status table has batch 14.

## Why
- Jin's spec counts a checkout or git store under a folder an outside jj workspace ignores as nothing. Question 83
  lists only files, and never enters a sub-folder holding `.git`, so the folder itself could not be judged.
- A sibling, not a change to 83: 83's answer and signature stay, so its callers are untouched. Folders are a
  different answer, topmost only, since nothing under a kept-out folder can be let back in.
- `is_ignored` and `ignored_folders` keep their git view (enclosing repository, `info/exclude`,
  `core.excludesFile`), which other tools rely on.
- A folder whose files alone are ignored is not listed, unlike git's `ls-files --directory`: Jin asks whether a
  folder is kept out, and its files are 83's answer. So the oracle is `check-ignore` per folder, not `ls-files`.
- An ignored nested repository is listed and not entered, matching git 2.56's own listing (checked: a `git init`
  folder under a `sub/` pattern is listed as `sub/`; one not ignored is not entered).
