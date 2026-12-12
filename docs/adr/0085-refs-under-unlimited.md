# ADR 0085: question 32's for-each-ref has no time limit

- Date: 2026-12-12
- Decided by: creator #2298 (for Bob), a fix-forward released as 1.0.5; Ccvcslib-Orc chose the form (#2299):
  `GitLimit::Unlimited`, as question 56's `replay` in 1.0.3
- Asked by: Orc-Jin (#32901)

## What changed in the spec
- Section 1, rule 7 and section 5, rule 3: question 32's `for-each-ref` runs with no time limit
  (`GitLimit::Unlimited`), no longer bounded and never taken as stuck. Other reads are unchanged.
- Section 33 notes the change; its total-limit test is now history.
- New section 34 with its test, and a batch 23 status row.

## Why
- Over about 20,000 loose refs under load the `for-each-ref` was still working at the 60 s total limit and
  answered `Unavailable`, so Jin could not move its old refs. The number of refs, not a hang, made it long.
- It is a read: a run stopped at a caller's deadline leaves nothing behind, so the total limit prevented no
  unrecoverable error. The cap on git processes still holds.
