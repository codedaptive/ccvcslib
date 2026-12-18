# ADR 0089: ccvcslib becomes a workspace of seven layer crates

- Date: 2026-12-17
- Decided by: Bob (creator #2404), choosing option A of the designer's M20 survey; crate names as creator gave them
- Asked by: Bob's test clean-up brief for every team (creator #2366), under the house design rule

## What changed in the spec
- New section 38: seven crates (`ccvcslib-data`, `-text`, `-api`, `-run-api`, `-git-run`, `-questions` and
  `ccvcslib`), each with one kind and the dependencies it may have; the `GitRun` interface with a stand-in and one
  contract suite; tests by kind with `CONDITIONS.md`; publication of all of them under one tag; Jin's feedback
  declarations.
- A batch 27 status row. `.github/workflows/release.yml` packages and publishes with `--workspace` and checks every
  crate's version against the tag.

## Why
- Jin selects tests by crate. In one crate every edit ran all 761 tests, and every test was too broad.
- The questions started git directly, with no interface, so no question could be tested without git.

## Not chosen
- One crate with layer modules (B): it gives the same seams but every edit still runs every test.
- Unpublished layer crates: cargo will not publish `ccvcslib` on dependencies that are not on crates.io.

## What it costs
- Seven crates on crates.io, which cannot be taken back, released together under one tag.
