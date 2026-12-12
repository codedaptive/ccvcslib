# ADR 0081: output counts as work, and the replay is never taken as stuck

- Date: 2026-12-11
- Decided by: creator #2092 (required, for Bob), a fix-forward released as 1.0.1; Ccvcslib-Orc chose the form
  (#2093, #2094): output read from git counts beside a running thread or cpu growth
- Asked by: Orc-Dan (#32331) and Orc-Wuji (#14832)

## What changed in the spec
- Section 1, rule 7: a git is working when a thread runs, its cpu time grew, or the crate read output from it
  (stdout or stderr) since the last look; stuck means none of the three. On Windows output counts beside cpu time.
- Section 1, rule 7: question 56's `replay` is never taken as stuck (`GitLimit::BoundedWrite`), named beside the
  index writers and the signing run; `cherry-pick` and `rebase`, not run by the crate, would be covered as index
  writers.
- Section 5, rule 3 names the three runs that are bounded and never taken as stuck.
- New section 30 and a batch 19 status row.

## Why
- At load 250 to 290 a healthy replay or ref move was quiet past 10 s, was stopped as stuck and answered
  `Unavailable`, so Wuji's joins failed three times running and its publish stopped halfway. Wall-clock quiet under
  load is not evidence of a hang; output is evidence of work.
- The replay writes objects, the same disk work that made the index writers `BoundedWrite` (ADRs 0065, 0072).

## Not changed
- Ref writes (questions 52, 53) keep no time limit (ADR 0068): no bounded ref write was left to move.
- Other object writers (questions 55 and 76, the unsigned `commit-tree`) stay plain bounded: rule 7 adds a
  subcommand by name when it is found to stall.
