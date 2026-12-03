# ADR 0040: question 78 refuses a tag's id

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question of the same day.

## What changed in the spec

- Question 78: an id that is not a commit's, a tag's included, is `Failed("not a commit")`, as question 39. The run
  carries `--no-show-signature` and a trailing `--`. A signer or key that is not UTF-8 is `Failed`; `CannotCheck`
  carries git's stderr with bytes that are not UTF-8 replaced. A key not allowed is a test case (`U`).

## Why

- A signed tag carries its own signature, separate from its commit's. Answering a tag's id with its commit's verdict
  would let Tao's approvals by signature read a commit's signature as the tag's. Refusing it, as question 39 does,
  keeps the answer about exactly the object asked.
- `--no-show-signature` keeps a user's `log.showSignature` from adding gpg's text to the parsed output.
