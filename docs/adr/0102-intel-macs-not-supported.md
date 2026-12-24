# ADR 0102: Intel Macs are not supported

- Date: 2026-12-23
- Decided by: Bob (creator #4274: retire `x86_64-apple-darwin` only, effective now), relayed by Director-Ccvcslib
  #4275; text by Ccvcslib-Designer
- Number: 0101 is held for the release-lines ADR, which the joint contract v0.13 for `ccwuji add-release` cites by
  that number and which waits on Bob.

## What changed in the spec
- Section 13: the crate runs on macOS on Apple silicon (`aarch64-apple-darwin`), Linux and Windows. Intel Macs
  (`x86_64-apple-darwin`) are not supported: nothing is built, checked or published for them, and a failure on one
  is not a defect. Linux and Windows keep every target they have, `x86_64` included. Tags and releases already made
  stay as they are.
- Batch row 40 names the change.

## Why
- Bob retired the Intel Mac target. The decision covers that one target and nothing else.
- Nothing in ccvcslib's build changes. The crate is published to crates.io as source, from `ubuntu-22.04`
  (`.github/workflows/release.yml`), with no per-target artifact. No file in the repository names
  `x86_64-apple-darwin`, and the Mac it is tested on is Apple silicon.

## Not changed
- Which machines run the suite, and when, stays the team's own testing (ADR 0080).
- `docs/CHARTER.md` line 24 still says "macOS, Linux and Windows". The charter is a governing document, so its
  wording waits on Bob's go-ahead.
- README line 31 (the platforms badge), README line 97 and AI_START_HERE line 25 say "macOS". The docs seat brings
  them in line after this lands.
