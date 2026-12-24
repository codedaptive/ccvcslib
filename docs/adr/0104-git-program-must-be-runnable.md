# ADR 0104: only a runnable file counts as the git found on PATH

- Date: 2026-12-24
- Decided by: Ccvcslib-Designer, answering Coord-lib #4542 on a point the spec left open. It came from the Neon
  defensive review of `cb4a631c` (creator #4514), confirmed by Ccvcslib-Orc and ordered to lib as #4520(a).

## What changed in the spec

- **New section 46.** On macOS and Linux, a candidate counts as the git found only when, after following links, it is
  a regular file with an execute bit set. On Windows, a `PATHEXT` that is empty, or names no extension, is taken as
  `.EXE`. The kept git is checked with the same test. A candidate that fails is skipped, and the search goes on.
- **Batch row 42.**

## Why

- The spec said git is found on absolute `PATH` entries only (sections 25 and 29), and nothing about which file counts.
  The code took any file named `git`. So a non-executable file earlier on `PATH` hid a working git later on it, and
  the call failed at the start. A shell's own `PATH` search skips such a file.
- An empty `PATHEXT` left no file name to try on Windows, so an installed git answered `Unavailable`.
- Links are followed because installed gits are often links (Homebrew). A test that refused links would make git
  disappear on those machines.
- Any execute bit counts, not only the one for the running user. This is a test of "a program", not a permission
  check. A git this user still cannot run fails at the start with the cause, as section 29 says.

## Not changed

- Only absolute `PATH` entries are searched; empty and relative entries stay skipped. SECURITY.md's guarantee holds.
- No signature changes. `Unavailable` still means no git was found (section 29).
