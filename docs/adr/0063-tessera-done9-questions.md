# ADR 0063: four reads for Tessera's Done 9 (v0.6.3)

- Date: 2026-12-07
- Decided by: Bob (creator, 2026-12-07: ccvcslib woken for one release with all four calls); spec by Ccvcslib-Designer
- Asked by: Orc-Tessera (codeteam-jj general log, 2026-12-07 15:01, 16:58, 21:06) and Designer-Tessera
  (Q-done9-teardown-vcs)

## What changed in the spec
- New section 15 with questions 79 to 82, all in `VcsReads`:
  - 79 `is_sparse`: whether any tracked path is left out of the working tree, read from the index file.
  - 80 `tracks_path`: whether the index holds a path or a folder, with one pathspec read.
  - 81 `ignore_rule_files_by_role`: the exclude files, including the common dir's `info/exclude`, each with its role.
  - 82 `worktree_link`: a working copy's `.git` entry, read from files only.
- Section 1, rule 4: question 80's path may start with `-`. Section 12 lists the four in `VcsReads`.

## Why
- Tessera's Done 9 is "every question to version control goes through ccvcslib". Today Tessera reads git's layout
  itself in three places, and it pays for a whole-index listing on every tool answer.
- 79 reads the index's skip-worktree marks, not `core.sparseCheckout`, because the marks are what leaves a path out,
  and the setting and the patterns file both outlive `sparse-checkout disable`. Index formats the reader does not
  handle fall back to one `ls-files -t`, so the answer never depends on the file reader alone.
- 81 is a new method beside question 5, not a change to it. Question 5's `Vec<PathBuf>` has callers, and they keep it.
- 82 answers where git fails (a half-removed worktree), so no git runs and no folder is required to exist.
