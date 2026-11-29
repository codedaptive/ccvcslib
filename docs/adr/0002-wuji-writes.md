# ADR 0002: Wuji's writes enter ccvcslib

- Date: 2026-11-28
- Decided by: Ccvcslib-Designer, under Bob's plan `PLAN-finish-wuji-2026-11-27.md:27-36` (Wuji step 2).

## What changed in the spec

`docs/spec/SPEC-wuji-questions.md` gains section 5: questions 52-70 for Wuji's writes W1-W3, W5-W19 and W21. W4
(the commit checks) and W20 (the operation label) wait for batch 3.

## Why

Charter point 3. The hooks git runs on its own during a ref move or a push stay on: they are git's behaviour, not
the library starting a program, so the charter's "runs no program but git" is kept. Writes that move files have no
total time limit, as the existing working-copy writes do, since their length grows with the repository.
