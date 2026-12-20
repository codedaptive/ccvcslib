# ADR 0093: lineage against the layer above, a recorded parent and trunk, and its watch paths

- Date: 2026-12-20
- Decided by: Ccvcslib-Designer, on Designer-Ting's amendments (#2828, through Orc #2829)

## What changed in the spec
- Section 39: `changes` are the tree difference against the layer above's commit, not since the merge base; each
  added or modified path carries its blob id; `LayerChange.path` is a `String` (Coord-lib #2826).
- The layer above is read from `branch.<b>.ccvcslibParent`, then a local upstream, then `ccvcslib.trunk`.
- New question 93b, `lineage_watch_paths`. Batch 31 row.

## Why
- Ting lays each layer over the one above; a list since the merge base would leave develop's newer content in a
  zone behind develop.
- Wuji will not set upstreams (Orc-Wuji #2824: a local upstream lets a bare pull or push move a zone around Wuji),
  and Ting reads no team's branch policy, so it will not call 93a. A config key git ignores lets the tool that
  makes a branch record its parent without changing what git does; the crate still decides no naming.
- Ting watches files, as it does for HEAD through question 86.

## Not chosen
- Reading Wuji's own folder record: another tool's format inside the crate. Wuji can write the key instead.
