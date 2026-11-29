# ADR 0029: question 57 takes an exclude starting with `-`

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Designer-Mortar's request (#378).

## What changed in the spec

- Question 57, `files_as_tree`: an exclude starting with `-`, of either kind, is taken as it is. It is no longer
  `Failed("not a usable exclude: ...")`. The other refusals stay (an empty, `.` or `..` part, a leading or trailing
  `/`, a NUL).
- Section 1, rule 4 names question 57 beside question 46 as taking a leading `-`.
- One more case to test: an exclude of each kind starting with `-`.

## Why

- **Wuji passes these, and git stores them.**
  - Wuji passes a `Path` exclude for every new file over its size cap, named as git lists it.
  - A build folder a repository configures is a `Folder` exclude.
  - A new over-cap file named `-big.bin`, or a build folder named `-out`, would make every save fail in a repository
    git accepts. Wuji step 2 is done only when gitio reaches git only through ccvcslib, so this blocks it as ADR
    0026's question 46 case did.
- **The refusal protected nothing here.** Rule 4 refuses a leading `-` so that a caller's value never reaches git as
  an option. Each exclude goes after `--`, and inside a `:(exclude,glob)` pathspec, so the argument git reads starts
  with `:`.
- **Checked on git 2.56,** on a temporary index with `add -A -- .`:
  - `:(exclude,glob)**/-out/**` left out `-out/x` and `a/-out/y`.
  - `:(exclude,glob)\-big.bin` left out the top `-big.bin` and kept `b/-big.bin`.
  - Every other file was taken, as in a run with no excludes.
- **The narrowing stays per question.** Every other question that refuses a leading `-` keeps refusing it until a
  caller needs otherwise.
- **An API change** (an exclude refused before now answers), riding the same tag as ADRs 0024 to 0028.
