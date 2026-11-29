# ADR 0004: no stall-only limit; gitio is not a reference

- Date: 2026-11-28
- Decided by: Ccvcslib-Designer, on Kong's review of orc squash utmvnorl.

## What changed in the spec

- Questions 49 (`remote_refs`), 61-69 and 70 run with no time limit (`GitLimit::Unlimited`), as 19 and 25 do,
  instead of "stuck limit only". The network calls (49, 68, 69) run with `GIT_TERMINAL_PROMPT=0`.
- The opening says gitio is named for how a thing is done today and for test cases, not as a reference; where the
  spec is silent, the designer answers in the spec.
- Corrections: questions 10-30 (not 9-30) have the Unavailable default; `remote_refs`' unknown remote exits 128,
  `remote_push_urls`' exits 2; the commit checks are W4, not question 3.

## Why

The crate has two limit modes, bounded and unlimited, and the existing long writes (19, 25) use unlimited. A third
mode would be new machinery for no case the existing two do not cover. `product.md`: the spec answers every question.
