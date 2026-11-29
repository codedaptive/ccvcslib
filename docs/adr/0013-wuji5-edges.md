# ADR 0013: edge cases of questions 52, 54, 60 and the label

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on lib's wuji-5 preflight through Ccvcslib-Orc (#147).

## What changed in the spec

- 52 (`move_refs`): `Stale` is found by reading the refs in the order given after git refuses; if all are at their
  expected values, the answer is `Failed` with git's message. No moves is `Moved` with no run; a repeated name, or a
  delete with `MustNotExist`, is `Failed` before the run.
- 54 (`commit_tree`): author and committer are independent; `<`, `>`, a line break or NUL in a name or email is
  `Failed` before the run; signing is always off.
- 60: with no trailers git still runs and formats the message.
- 72: a `None` label sets and removes nothing.

## Why

- Reading the refs gives the true stale ref whatever git's wording. Ccvcslib-Orc first answered lib that, with no
  mismatch, the ref git named is `Stale`; that would call a held lock or a hook's refusal stale when every ref is
  where the caller expected. Such a refusal is not a stale value, so it is `Failed`, as mortar's gitio also treats it.
- Signing starts gpg or ssh, a program other than git (charter, "What it does not do").
- The rest writes down what lib built on Ccvcslib-Orc's answers.
