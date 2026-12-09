# ADR 0068: ref writes run with no time limit (v0.6.9)

- Date: 2026-12-09
- Decided by: Bob (creator #1262, required); spec by Ccvcslib-Designer
- Asked by: Orc-Wuji for Wuji 0.9.3, through Ccvcslib-Orc (#1263)

## What changed in the spec
- Section 1, rule 7 and section 5, rule 3: question 52's `update-ref` and question 53's `symbolic-ref` run with no
  time limit (`GitLimit::Unlimited`). Only a caller's deadline or cancel handle stops them.
- New section 19 holds the tests; the status table has batch 11.

## Why
- `update-ref` runs the repository's `reference-transaction` hook. In every ccwuji repository that hook is ccwuji's
  guard, which prints nothing and was slow under load (a no-op took 49 s). The stuck check stopped git
  mid-transaction. That left the ref's `.lock` behind and half a publish done (codeteam-jj `main.lock`, wuji and jin
  `develop.lock`). Mortar #26873 was the same kind of fault, for index writers.
- Not "never stuck, but keep the total limit", as rule 7 gives the index writers: the 49 s hook is already near the
  60 s total, and a kill at the total leaves the same lock. A hook's time is the repository's, not the crate's to cap.
  The caller who needs a bound sets a deadline; section 11's stop sends `SIGTERM` first, so git removes its own lock.
- The crate keeps three limit modes; this moves two questions into the unlimited one.
- Push and fetch are unlimited already. The crate runs no `branch`, `tag` or `pack-refs`, so there was nothing more to
  list.
