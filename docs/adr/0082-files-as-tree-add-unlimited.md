# ADR 0082: question 57's add has no time limit

- Date: 2026-12-12
- Decided by: creator #2112 (for Bob), a fix-forward for 1.0.2 (written for 1.0.1, which shipped without it, Orc #2145); Ccvcslib-Orc sent it to lib (#2113)
- Asked by: Orc-Ting (#32355)

## What changed in the spec
- Section 1, rule 7 and section 5, rule 3: question 57's `add --sparse -A` runs with no time limit
  (`GitLimit::Unlimited`), not bounded and never taken as stuck. Its `read-tree` and `write-tree` are unchanged.
- Section 23 notes the change; its total-limit test is now history for the `add`.
- New section 31 with its test, and a batch 20 status row.

## Why
- Over Ting's large sparse `zwt/tools` folder the `add` ran past the 60 s total limit twice in a day, and the
  question answered `Unavailable`. Its size, not a hang, made it long.
- Rule 7 already lets an index writer run with no time limit. This one writes only a private index the question
  removes on every return, so a run that is stopped at a caller's deadline leaves nothing half-written in the
  working copy.
