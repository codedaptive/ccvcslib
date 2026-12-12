# ADR 0086: question 62 refuses an untracked file at a path the move removes

- Date: 2026-12-12
- Decided by: creator #2323 (for Bob), a fix-forward released as 1.0.6; Ccvcslib-Orc took it as a fix under
  question 62's `Refused(paths in the way)` (#2325)
- Asked by: Orc-Wuji (#33526)

## What changed in the spec
- Question 62: an untracked, not ignored file at a path the move removes is in the way, beside one at a path it
  adds; the checked list gains git's `would be removed by merge` message.
- New section 35 with its test, and a batch 24 status row.

## Why
- Git's check refuses that case with its own message, which the crate did not read, so the question answered an
  error where the spec promised `Refused` with the paths in the way.
- Refusing keeps an untracked file the move does not own; the crate never loses a caller's work.
