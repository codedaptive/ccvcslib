# ADR 0107: questions 4, 5 and 6 answer paths as stored

- Date: 2026-12-28
- Decided by: creator (#5922: preserve exact bytes in native path APIs, never substitute), through Ccvcslib-Orc #5924,
  on Ting's sev 1 (creator #5918, Ccvcslib-Orc #5920); written by Ccvcslib-Designer.

## What changed in the spec
- New section 48: `WorkingCopyFiles`' three lists and `untracked_folders`, `ignored_folders` and
  `nested_repositories` answer `Vec<PathBuf>` holding the bytes git printed on macOS and Linux; elsewhere a name that
  is not UTF-8 is `Failed`, as question 27's is.
- Question 4's recursion into active submodules is stated, with no fallback to a non-recursive listing: a failed
  recursive listing is `reply_error`'s answer (Kong #5961).
- Every gitlink of the plain listing must appear in the recursive one, as its own entry or as a prefix, or pass an
  empty-index check; otherwise `Failed`: git 2.54 drops a submodule whose git folder is gone and exits 0 (Kong #5981).
- The rule holds at every recursed level, one plain listing per recursed submodule (Kong #5992).
- Off unix, the shared bytes-to-path conversion names the entry: `path is not valid UTF-8: <entry>`, bytes as `\xNN`,
  for every caller (creator #6027, Ccvcslib-Orc #6030).
- No listing is decoded as text; question 4's skip-worktree check looks for the path's own bytes.
- A public type change, so 1.7.0 under rule 17; internal, no release. Batch row 45.

## Why
- The listings replaced bytes that were not UTF-8 with U+FFFD, so `caf\xe9` and `caf\xff` became one name that
  exists nowhere, and on Linux a present skip-worktree file was left out (creator #5918).
- Questions 15 and 27 already answer paths as stored; these listings now agree with them.

## Not chosen
- `Failed` on a name that is not UTF-8, with the types kept (Ccvcslib-Orc #5920, first written here): creator ruled
  for exact bytes (#5922); a listing that fails on one name answers nothing for the rest.
- Dropping the entries that are not UTF-8: a silent partial answer.
