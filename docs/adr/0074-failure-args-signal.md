# ADR 0074: a failure names the git it ran and the signal that ended it (v0.7.0)

- Date: 2026-12-09
- Decided by: Bob (creator #1478, the ruling); shape by Ccvcslib-Designer
- Asked by: Orc-Wuji (#28582 item 3), through Ccvcslib-Orc (#1479)

## What changed in the spec
- New section 25: a git ended by a signal that the crate did not send still answers `Failed`, as it already did,
  and now carries `signal: Some(n)`. The crate's own stuck and total-limit stops stay `Unavailable`, and a stop for a
  deadline stays `Stopped`.
- Corrected the same day (Ccvcslib-Orc #1483, Coord-lib #1482): the first text said such a git answered
  `Unavailable` before. It answered `Failed` with `exit_status: None` (src/reply_error.rs:15-16).
- `VcsFailure` gains `args: Vec<String>` and `signal: Option<i32>`. It is now `#[non_exhaustive]`, with
  `VcsFailure::new(message, exit_status)` as the way to build one.

## Why
- A `Failed` with no exit code and only git's stderr hid the one fact Wuji needs to report the fault: that a
  signal ended git, and which git it was.
- Args are as run, the crate's own `-c` settings included. Those settings are constants, not secrets, and they are
  part of what ran. Without them, the command line could not be reproduced.
- Environment values and stdin are never included: they can carry credentials, and nothing in the failure needs them.
  A URL's user part is masked for the same reason. Paths, refs and messages stay in. They are the caller's own data,
  given back to the caller, and the crate logs nothing. This answers Ccvcslib-Orc's point that argv puts paths in
  logs: whether to log them is the caller's choice.
- `#[non_exhaustive]` with a constructor: adding public fields already breaks any caller that builds a `VcsFailure`
  literally, so the fields go in now with the attribute, and later fields break no one. Callers pin a tag, so no
  caller takes this change without choosing it. Bob placed it in the same tag as section 24; since it breaks the public
  surface, Ccvcslib-Orc named that tag v0.7.0, as 0.6.0 was for the last breaking change (Kong #1498).

## Settled while building (Ccvcslib-Orc #1526; Kong qlrrmwzv#3, #4; Coord-lib #1525)
- Each URL is masked on its own, from just after its `://` to the last `@` before the next `://` or the end of the
  argument or message (Kong #1532, #1546). `message` is masked by the same rule as `args`, since git's own errors
  print such a password (Coord-lib #1540). Lib and Ccvcslib-Orc first proposed stopping at the first `/`, `?` or
  `#`, as RFC 3986 and git read the authority. For a password holding one of those
  unencoded, that shows the rest of the password. Masking too much is harmless; showing part of a secret is not.
- A push killed by an outside signal after printing every record answers `Failed`, as built. A killed push is not
  known to be complete. Section 25's "unchanged" now says so.
