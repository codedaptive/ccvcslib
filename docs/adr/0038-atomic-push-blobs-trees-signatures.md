# ADR 0038: all-or-none push, blobs and trees from bytes, commit signatures

- Date: 2026-12-02
- Decided by: creator for Bob (2026-12-02: three more asks from Orc-Mortar and Orc-Tao into v0.5.0, spec by the designer); the spec text by
  Ccvcslib-Designer.

## What changed in the spec

- Section 14, new: question 69a `push_refs_atomic`, 76 `write_blob`, 77 `tree_of_entries`, 78 `commit_signature`.
- Section 12's lists name them; status table row 6.

## Why

- **69a as a new method,** not a flag on 69: `push_refs`' signature stays, and the all-or-none answer differs (git's
  `atomic push failed` for the refs not refused). A remote without atomic support is `Failed`, never a ref-by-ref
  push, as Wuji asked. The ref not refused keeps git's verbatim reason in `Other`, so `PushRefusal` gets no variant.
- **77 through a temporary index,** not `mktree`: `mktree` takes one folder level only (checked on 2.56: it refused
  `att/x.bin`, "contains slash"), and question 59 already makes trees this way.
- **78 corrects git's `N`.** Git answers `N` (no signature) for a signed commit it cannot check, such as an
  ssh-signed commit with no allowed-signers file (checked on 2.56). Tao's approvals by signature would read that as
  "unsigned" and skip a real check failure, so the library reads the commit's `gpgsig` header and answers
  `CannotCheck` there.
- **No new floor:** `push --atomic`, `hash-object --no-filters` and the `%G?` format are older than 2.46.
