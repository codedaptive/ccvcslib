# ADR 0008: question 44 below git 2.40

- Date: 2026-11-28
- Decided by: Ccvcslib-Designer, on Kong's question (orc squash vmnonokk) through Ccvcslib-Orc (#109).

## What changed in the spec

Section 7: question 44 does not check git's version itself; below 2.40 its id may follow the working copy's
attributes; the caller asks question 71 once.

## Why

It is the rule section 7 already gives the writes. A check inside question 44 would add a git run to every call,
and Wuji already asks 71 once for its 2.46 floor, which covers 2.40.
