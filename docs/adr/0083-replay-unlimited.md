# ADR 0083: question 56's replay has no time limit

- Date: 2026-12-12
- Decided by: creator #2216 (required, for Bob), a fix-forward released as 1.0.3; Ccvcslib-Orc chose the form
  (#2218): `GitLimit::Unlimited`, not `BoundedWrite`
- Asked by: the teams whose joins were blocked (Dan, Ting, moot), through creator #2216

## What changed in the spec
- Section 1, rule 7 and section 5, rule 3: question 56's `replay` runs with no time limit (`GitLimit::Unlimited`),
  no longer bounded and never taken as stuck. Its `replay -h` probe is unchanged.
- Section 30 notes the change; its total-limit test is now history.
- New section 32 with its test, and a batch 21 status row.

## Why
- Under load 160 to 276 a healthy replay of 4 to 6 commits ran past the 60 s total limit and answered
  `Unavailable`, blocking joins on three teams. Its size under load, not a hang, made it long.
- The replay writes only objects and moves no ref, so a run stopped at a caller's deadline leaves unreferenced
  objects and nothing half-done; the total limit prevented no unrecoverable error.
