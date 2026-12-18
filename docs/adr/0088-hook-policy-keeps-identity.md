# ADR 0088: under the hook policy, git keeps the caller's identity

- Date: 2026-12-17
- Decided by: creator #2394 (for Bob), released in 1.1.0; Ccvcslib-Orc sent it (#2395); lib's pick that every run
  under `Hook` keeps them (#2397)
- Asked by: Wuji (W-identity)

## What changed in the spec
- New section 37: what the two `GitEnvPolicy` values remove, written down for the first time, and `Hook` keeping
  `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`, `GIT_COMMITTER_NAME` and `GIT_COMMITTER_EMAIL`.
- Question 74's hook environment points to section 37; a batch 26 status row.

## Why
- A harness that sets who commits is a caller's choice git honours; removing it made the crate decide identity,
  which the charter leaves to the caller.
- The four name a person, not a repository, store or config, so keeping them leaves the policy's purpose whole.
- The dates stay removed: an outer git run's date must not date a new commit.

## What it changes for callers
- Under `Hook` only, and only where the caller sets the four: question 56's committer, the reflog identity of ref
  writes, and what hooks see. A question given a `Person`, or `None`, sets or removes the identity on its own run.
