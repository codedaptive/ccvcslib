# ADR 0019: rule 9 also sets GIT_ADVICE=0

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Ccvcslib-Orc's note from lib (#246, #248).

## What changed in the spec

Section 1 rule 9 now also sets `GIT_ADVICE=0` on every run it covers, so git's graft-file hint never reaches stderr.

## Why

On git 2.56, `GIT_GRAFT_FILE=/dev/null` makes git print a deprecation hint on stderr. A reply that reads git's words
took it for part of them: a replay conflict (question 56) read as `Failed`. Question 44 already silences the same
hint with `-c advice.graftFileDeprecated=false`; one variable covers every run rule 9 covers, and no advice hint
helps a reply that reads stderr. Lib built it (zone/lib 94a4c970). Git reads `GIT_ADVICE` from 2.46.0, the write
floor, so every write has it; below that a read's `Failed` text may carry the hint, and no answer changes.

The same change adds Kong's correction (#240) to ADR 0017's reason: a push to a URL that matches a configured
remote's URL also moves that remote's tracking refs.
