# ADR 0058: outside the cone, base's entries stay even under a Path exclude

- Date: 2026-12-03
- Decided by: Ccvcslib-Designer, on Coord-lib's question #768 (Bob away)

## What changed in the spec
- Question 57, `Path` exclude: a folder's files gone from disk go from the tree, except in a partial copy an entry
  outside the cone, which keeps `base`'s value.
- Question 57: the cone is read from the copy's sparse patterns (`sparse-checkout check-rules`, git 2.41), so an
  entry only `base` holds is placed too; `core.sparseCheckout=true` with no sparse-checkout file is `Failed`.

## Why
- Outside the cone every entry is absent from disk by design, so absence there says nothing about the caller's
  files; the cone rule (ADR 0056) must govern. The wording matches lib's build (wo/lib/req-lib-q57-cone a2193da0).
