---
version: v0.2
---
# ADR 0111: Ask for the branch without inspecting tracked files

- **Superseded by [ADR 0112](0112-lineage-checkout.md) on 2027-01-01.** The premise below was incorrect.
  Ting has no branch-only callers. Question 35a was withdrawn before delivery.

- Date: 2027-01-01
- Decided by: Ccvcslib-Designer on Coord-lib #6529 and Ccvcslib-Orc #6530, within Bob's authorization for
  Ting #47067. Creator relayed the scope in #6516: “Identify existing supported API or make minimum tested stable fix.”

## What changed in the spec

Question 35a adds `checked_out_branch` to `Vcs` and its `VcsReads` capability. It answers only the full local
branch ref for the working copy containing the supplied folder. An unborn branch has a name. Only detached HEAD
has none. Checking for a working copy first keeps a bare repository's HEAD from passing for a checkout.

## Why

Ting needed only a branch name. Its 51 status calls scanned 1,981,044 held entries (creator #6523). Leaving the
index unwritten did not prevent the scan. Question 38 lists all copies and reports no branch for both bare and
detached entries. Question 35 promises a branch and commit observed together; reading them separately could pair
a branch with another checkout's commit.

Ting can replace `vcs.checked_out(dir)?.branch` with `vcs.checked_out_branch(dir)?` where it needs only the
branch. Changing the dependency pin alone leaves those calls on the status path. The paired read and the separate
working-copy change check keep their contracts.
