# ADR 0098: questions 12 and 17 take a path starting with `-`

- Date: 2026-12-22
- Decided by: Ccvcslib-Designer, on Tao's ask (creator #3754, Ccvcslib-Orc #3755), while Bob was away.

## What changed in the spec

- Section 1, rule 4 names questions 12 (`file_at_revision`) and 17 (`file_bytes_at_revision`) among the questions
  that take a path starting with `-` as it is. A path starting with `-` is no longer `None` without running git.
- Such a path gets the answers every path gets: its text or bytes, `None` when the revision has nothing there, and
  git's own error as `Failed` (rule 5).
- Batch row 37. The signatures are unchanged.

## Why

- **The refusal guarded nothing.** Rule 4 refuses a leading `-` so that a caller's value never reaches git as an
  option. Questions 12 and 17 pass the path to git only inside `<revision>:./<path>`, one argument that starts with
  the revision's hex digits, so git never reads it as an option.
- **It gave wrong answers.** A file named `-x` is one git stores, and question 17 answered `None` for it, as if the
  revision had nothing there. Tao needs git's own answer for such a path. In a partial clone with the object
  missing, that answer is an error, not `None`.
- **Checked on git 2.54:**
  - `show <rev>:./-x` printed the file `-x`.
  - `show <rev>:./-y`, run in `a`, printed `a/-y`.
  - `show <rev>:./-d` printed the listing of the folder `-d`.
  - `show <rev>:./-nope` exited 128 with `fatal: path '-nope' does not exist in '<rev>'`.
- **The same kind of call as ADRs 0026, 0029 and 0030:** a refusal on one question, lifted when a caller needs it
  and git takes the value as a path. Every other question that refuses a leading `-` keeps refusing it.
- **Behaviour only, a fix:** paths that answered `None` now answer what the revision holds. Under rule 17 that is a
  third-number release, 1.3.1.
