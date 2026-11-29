# ADR 0011: questions read what is stored, not replace refs or grafts

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on lib's wuji-3 finding through Ccvcslib-Orc (#138).

## What changed in the spec

Section 1 rule 9: every question from 31 on runs git with `GIT_NO_REPLACE_OBJECTS=1` and `GIT_GRAFT_FILE=/dev/null`.
Question 51 is the exception.

## Why

With a replace ref, question 39 answered the replacement's bytes, against its own promise that its answer rebuilds
the same id, and 40-43 walked replaced history. Wuji's replays keep ids only if every id it reads and writes is the
stored one, and a working-copy write given a tree id must write that stored tree. The rule covers every question
from 31 on, not only the reads and object writes, so no question disagrees with another about what an id means.
Question 51 stands for what plain git prints for the user, which follows replace refs, so it keeps plain git's
behaviour as it keeps the user's configuration.
