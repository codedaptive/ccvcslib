# ADR 0076: v0.7.2 run on macOS, Linux and Windows

- Date: 2026-12-10
- Decided by: Ccvcslib-Designer, within milestone 17 (Bob via creator #1648: fix the code, never soften the doc)
- Asked by: Coord-lib #1741, through Ccvcslib-Orc #1743

## What changed in the spec
- Section 13 records that v0.7.2's whole suite passed on Linux (WSL2 Ubuntu) and native Windows at the release
  commit (at lib df4a857: native Windows (NT 10.0.26300.0, git 2.56.1.windows.1) 666 passed, 0 failed; WSL2 Ubuntu 24.04.5 (git 2.56.1) 769 passed, 0 failed, 1 ignored; Nagatha #1750, records m17-df4a857-windows.log and m17-df4a857-linux.log), and that the README cites it. ADR 0061's "not run" holds for the tags before v0.7.2.

## Not changed
- A tag still waits only on macOS. Section 13 is Bob's ruling (creator #888); making the Linux and Windows runs a gate
  for every tag reverses it, so it is on Bob's next-review list.
