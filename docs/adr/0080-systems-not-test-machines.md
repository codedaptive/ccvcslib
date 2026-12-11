# ADR 0080: section 13 names the systems, not the test machines

- Date: 2026-12-11
- Decided by: Bob (creator #1959, required, to Ccvcslib-Orc and the Backporter: the README states only the
  platforms, macOS | Linux | Windows, and drops every line about where or how it was tested; "Our testing protocol
  is nobody else's business; Linux and Windows testing happens internally")
- Asked by: Ccvcslib-Orc (#1965), after cutting the testing lines from README, AI_START_HERE, SECURITY and CHANGELOG

## What changed in the spec
- Section 13 is now "The systems it runs on". It says the crate runs on macOS, Linux and Windows, keeps the
  Windows-form rule and the rule for a test that cannot hold on a system, and leaves which machines run the suite,
  and when, to the team's own testing.
- Removed from section 13: the macOS-only landing gate, "Windows and Linux ... not run", the v0.7.2 run record on
  Linux and Windows (machines, builds, counts, record names), and the README's tested-systems sentence. That
  sentence became false when Orc cut the line from the README.
- Section 27, step 5 no longer says the Windows flag is "Not run on Windows (section 13)".
- The batch 6 status row names section 13 by its new title.

## Why
- Bob made where and how the crate is tested internal. Linux and Windows are tested internally, so "not run" was
  false as well as unwanted.
- What the code promises (the three systems, the Windows form, a test saying why it skips a system) is product, and
  stays. Which machines and gates run the suite is process, and the spec does not set process.

## Not changed
- ADRs 0034, 0047, 0061 and 0076 keep their machine names and run records as history. Like the spec, `docs/adr` is
  not on public `main` (checked at 9c8c396), so nothing published carries them.
