# ADR 0110: git's broken-gitfile wording means no working copy

- Date: 2026-12-30
- Decided by: Ccvcslib-Orc (#5608: the same answer on every OS), built in lib squash cd25e164. Written into the spec
  by Ccvcslib-Designer, settling finding olnwomwllspnrnyxwnqwyskslksvomlm#1 on Bob's closeout direction (creator
  #6350).

## What changed in the spec
- Section 26: git reports no repository in one of two ways, matched without regard to case: "not a git
  repository", and "gitfile does not point to a valid repository" (a `.git` file whose target is not a repository).
  Both answer `NotAWorkingCopy` on every OS.
- Section 28, question 92: the second read (`git rev-parse --show-toplevel`) treats either wording at exit 128 as no
  working tree and joins the origin to `dir` made absolute, beside the existing "must be run in a work tree" exit.

## Why
Some gits print the gitfile wording where others print "not a git repository" for the same broken `.git` file, so a
question answered `NotAWorkingCopy` on one OS and `Failed` on another. Ccvcslib-Orc chose one answer everywhere, and
lib built it in the shared `stderr_means_no_working_copy` (used by `reply_error` and `git_config_origin`). The code
was right and the spec named only the first wording; this change corrects the spec. No code changes.
