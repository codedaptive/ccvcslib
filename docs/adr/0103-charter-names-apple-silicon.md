# ADR 0103: the charter names macOS on Apple silicon

- Date: 2026-12-24
- Decided by: Bob, through creator #4412, relayed by Director-Ccvcslib #4413: "Apple Silicon only on macOS is
  already Bob's decision. Align charter wording accordingly, preserve Linux and Windows." Text by Ccvcslib-Designer
  (CCV-CHARTER-PLATFORMS).

## What changed
- `docs/CHARTER.md`, "What is always true", item 3 now reads "It works the same on macOS on Apple silicon, Linux and
  Windows." It used to say "macOS".
- The spec does not change. Section 13 has said this since ADR 0102.

## Why
- ADR 0102 put Bob's retirement of `x86_64-apple-darwin` into spec section 13. It left the charter line for Bob's
  go-ahead because the charter is a governing document. Bob gave the go-ahead in creator #4412.
- Linux and Windows keep every target they have.
