# ADR 0072: every git that writes an index is never taken as stuck (v0.6.13)

- Date: 2026-12-09
- Decided by: Bob (creator #1433, required); spec by Ccvcslib-Designer
- Asked by: Orc-Wuji, through Ccvcslib-Orc (#1434)

## What changed in the spec
- Section 1, rule 7: the never-stuck rule covers any git the crate runs that writes an index. It names `add`,
  `commit`, `checkout-index`, `restore`, `checkout` and `sparse-checkout set`/`add` beside `read-tree`,
  `update-index` and `write-tree`. It also covers a writer added later, without a new entry. It never adds a limit
  to a write that has none.
- New section 23 holds the tests. The status table has batch 15.
- Section 16, question 83: the folder entry git gives for a nested repository is "where this answer lists none of its
  files" (Kong #1406).

## Why
- `ccwuji save` saw question 57's `add` quiet for 8 to 12 s under load, mostly in system time, and stopped as stuck.
  This is Mortar #26873 again, for another subcommand. Naming the subcommands one release at a time cost a release
  each time, so the rule now names the class.
- Ccvcslib-Orc proposed moving every listed writer to `BoundedWrite`. The code shows that all of them except question
  57's `add` (src/git_files_as_tree.rs:65) already run `Unlimited`. `BoundedWrite` would add a 60 s total to those
  writers, and a kill at that limit leaves `index.lock` behind. That is the fault section 19 removed for ref writes.
  So those writers keep `Unlimited`, and only question 57's `add` moves.
- Question 83's earlier text, "where this answer lists files", wrongly implied that files inside the nested
  repository were listed. None of them is listed.
