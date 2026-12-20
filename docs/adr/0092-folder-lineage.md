# ADR 0092: a folder's lineage for Ting's layered index

- Date: 2026-12-20
- Decided by: Bob (creator #2816: ccvcslib answers depth, ancestors or flat for Ting); the shape by Ccvcslib-Designer
  (#2819), agreed by Ccvcslib-Orc (#2820); Designer-Ting's agreement asked

## What changed in the spec
- New section 39: questions 93 `lineage` and 93a `lineage_along` on `VcsReads`, answering `Flat` or the layers from
  the origin down, each with its branch, commit, merge base and changed paths. Batch 30 row.

## Why
- Ting's overlays re-held whole diffs on stale checkouts. Bob's model: layers follow version-control ancestry only,
  and Ting asks ccvcslib, not git.
- Git records no branch parent. A branch's local upstream is git's own record of one, so 93 follows it and the crate
  decides no team's naming. Wuji does not set upstreams today (asked through Orc), so 93a lets the caller name the
  chain; either answer fits.
- Changes since the merge base are the layer's own delta, as the brief asks; `base` lets Ting see a layer behind
  the one above.

## Not chosen
- Finding the parent by merge base over every local branch: costly and ambiguous.
- Reading Wuji's branch names (`req/`, `zone/`): a team's policy, which the charter keeps out of the crate.
