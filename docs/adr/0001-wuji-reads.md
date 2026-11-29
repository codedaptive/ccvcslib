# ADR 0001: Wuji's reads enter ccvcslib

- Date: 2026-11-28
- Decided by: Ccvcslib-Designer, under Bob's plan `PLAN-finish-wuji-2026-11-27.md:27-36` (Wuji step 2).

## What changed in the spec

`docs/spec/SPEC-wuji-questions.md` is new. It sets the conventions every new question keeps (section 1), names the
three asks existing questions already answer (R1 by 1, R13 by 2, R16's bytes by 14), and specifies questions 31-51
for Wuji's other reads, including a branch field added to question 7's `SiblingWorkingCopy`.

## Why

Charter point 3: the library carries what Code Chi Wuji reads and writes, through neutral questions. Designer-Mortar
listed what Wuji reads today through mortar's `gitio`; reads come first because none depends on the three open
charter points (hooks, version floor, label names), so the lane can build while those settle.

Question 35 reads the branch and commit in one run, unlike gitio's two, so the answer is one that stood together.
