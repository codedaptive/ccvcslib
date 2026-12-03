# ADR 0050: stuck means no thread runs; a push by URL promises no tracking ref

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question #632 (Bob away), from Orc's Linux run (#629)

## What changed in the spec
- Section 1, rule 7: a git is stuck only when no thread of its process is running or ready to run; on Linux every
  task's state is read.
- Question 69: only a configured remote's name promises that git moves the tracking ref. For a URL or a path the
  library promises nothing about tracking refs and never writes one itself. The exact-URL half of the test goes.

## Why
- Reading only the main thread on Linux called a git stuck while its worker threads ran; macOS already reports the
  whole process.
- The exact-URL promise was git's behaviour on the git it was checked on, not a rule git keeps: 2.53 left
  `refs/remotes/origin/exact` unset. Writing the ref in the library risks a double update on gits that do move it,
  and raising the floor for this alone costs every caller.
