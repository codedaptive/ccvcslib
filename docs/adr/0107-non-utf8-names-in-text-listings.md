# ADR 0107: listings of names as text fail on a name that is not UTF-8

- Date: 2026-12-28
- Decided by: Ccvcslib-Designer, on Ting's sev 1 through creator #5918 and Ccvcslib-Orc #5920, which recommended it.

## What changed in the spec
- New section 48: questions 4 (`files`) and 6 (`untracked_folders`, `ignored_folders`, `nested_repositories`) answer
  `Failed` naming the entry, its non-UTF-8 bytes written as `\xNN`, when any name git prints is not UTF-8.
- Question 4's skip-worktree check runs only on names that passed. Batch row 45.

## Why
- These questions decoded git's output with replacement characters, so `caf\xe9` and `caf\xff` both became
  `caf\u{FFFD}`: two files as one name that exists nowhere, and on Linux a present skip-worktree file was left out
  (creator #5918). An answer that names files that do not exist is not usable (convention 5).
- Questions 15 and 27 already answer every name as bytes, so a caller that needs them has them.

## Not chosen
- Changing these answers to `PathBuf`: a breaking change to `Vcs` for every caller, and it duplicates questions 15
  and 27.
- Dropping the non-UTF-8 entries and answering the rest: a silent partial answer, which a caller cannot tell from a
  whole one.
