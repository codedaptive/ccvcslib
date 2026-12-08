# ADR 0065: writers never stopped as stuck, a copy made whole, fresh stat data, `.jj` skipped (v0.6.5)

- Date: 2026-12-08
- Decided by: Bob (creator #1032, approved 2026-12-08); spec by Ccvcslib-Designer
- Asked by: Mortar (#26873, #26736, #26828) and Jin (#26490), through Ccvcslib-Orc (#1037)

## What changed in the spec
- Section 1, rule 7: a bounded run of `read-tree`, `update-index` or `write-tree` is never taken as stuck; only the
  total limit applies to it (`GitLimit::BoundedWrite`, a third mode, section 5, rule 3). `checkout-index` is not
  listed: every run of it is unlimited already.
- New question 85, `sparse_off`, in `VcsWorkingCopies`: a working copy made whole, as `sparse-checkout disable`.
- Question 65: the index ends with the stat data of the files it wrote (`checkout-index -u`), and the lock is named.
- Question 83: an entry named `.jj` is skipped at any depth.
- New section 17 holds the tests; section 12 and the status table list the changes.

## Why
- Rule 7: the stuck test reads thread state and cpu growth. A writer waiting on a busy disk shows neither, so under
  load Wuji's squash had a plain `read-tree` stopped at 10 s (Mortar receipt d0f5247dbec12896). Naming the writers is
  narrow and testable. Counting disk I/O as work was the other way: it would need a new reading on each system, and
  it would change every read's stall guard. Reads keep the stuck limit.
- 85: Mortar needs a whole copy back without losing local work. Git's own `disable` keeps edits, deletions and
  untracked files. The no-index case covers a copy question 64 made.
- 65: without `-u`, every file stays stat-dirty until something refreshes the index.
- 83: walking a jj store costs time on every read and finds nothing Jin uses. Skipping `.jj` as `.git` is skipped
  keeps the signature; it is the one place the answer departs from git's listing.
