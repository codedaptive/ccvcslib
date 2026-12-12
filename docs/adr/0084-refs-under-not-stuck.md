# ADR 0084: question 32's for-each-ref is never taken as stuck

- Date: 2026-12-12
- Decided by: creator #2255 (for Bob), a fix-forward released as 1.0.4; Ccvcslib-Orc chose the form (#2257):
  `GitLimit::BoundedWrite`, the 60 s total limit kept
- Asked by: Orc-Jin (#32744)

## What changed in the spec
- Section 1, rule 7: question 32's `for-each-ref` is named as a read that is never taken as stuck; only the
  total limit applies to it. Other reads keep the stuck limit.
- Section 5, rule 3 names it among the runs that are bounded and never taken as stuck.
- New section 33 with its test, and a batch 22 status row.

## Why
- Under load 160 to 280 the `for-each-ref` showed no output, no running thread and no cpu growth past 10 s and
  answered `Unavailable`. Rule 7 already adds by name a subcommand found to stall that way.
- It is a read: a stop at the total limit leaves nothing behind, so the total limit alone still bounds it.
