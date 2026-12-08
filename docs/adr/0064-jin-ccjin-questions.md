# ADR 0064: two file-only reads for Jin's ccjin (v0.6.4)

- Date: 2026-12-08
- Decided by: Bob (creator #986, approved 2026-12-08); spec by Ccvcslib-Designer
- Asked by: Jin (#26263, #26388) and the runners (#6265, #6421), through Ccvcslib-Orc (#989)

## What changed in the spec
- New section 16 with questions 83 and 84, both in `VcsReads`, neither running git:
  - 83 `folder_ignored_files`: the files a folder's own `.gitignore` files keep out, no other rules read.
  - 84 `sparse_leaves_out`: whether the sparse patterns file leaves a path out, cone and no-cone alike.
  - One matcher for git's ignore-pattern rules, written in the crate and shared by both.
- Section 15, question 79: its fallback read is `git ls-files -t -z -- :/`, as built (Kong's fix-forward
  prlxwppz#2); section 1, rule 4 names that read among those run without `GIT_LITERAL_PATHSPECS`.
- Section 12 lists the two in `VcsReads`; the status table gains batch 8.

## Why
- 83: no ignore question today reads a folder's own `.gitignore` files without a `.git` (question 81 gives such a
  folder only its `ExcludesFile` entry), and inside a parent repository they answer with the parent's rules.
  Jin's outside folder (a jj workspace that is not colocated) has rules of its own only. Reading the files answers
  that with no git run and no index written; the tests hold each answer to git's own, run with a git dir just made
  by `git init`.
- 84: question 37 gives only cone folders and fails in no-cone mode, and the matcher in `mark_outside_cone` is
  internal and runs git. A cone file is a narrower form of full patterns, so one matcher answers both modes and the
  mode setting need not be read. The answer is the file's, whether sparse checkout is on or not; question 79 says
  whether it is.
