# ADR 0079: a git that cannot be started says why, after two more tries (v0.7.3)

- Date: 2026-12-11
- Decided by: creator, for Bob (#1874): "a spawn that fails is Failed(VcsFailure) with the step, git path and errno
  text; Unavailable stays for no git found; plus the two back-off retries on EAGAIN/EMFILE/ENFILE. No 0.8.0. Ship it
  in v0.7.3"; the shape by Ccvcslib-Designer, the form being the designer's pick (#1868)
- Asked by: Orc-Wuji (#1860; creator #13894, Dan #30681), through Ccvcslib-Orc (#1861)

## What changed in the spec
- New section 29. A git that is found but cannot be started answers `Failed`, carrying the program, the folder, the
  OS's words and number (`os_error`) and the arguments it tried. `Unavailable` keeps only "no git found" and the
  crate's own stop at its limits. `EAGAIN`, `EMFILE` and `ENFILE` are tried twice more, after 100 ms and 400 ms, on
  every system but Windows.
- Section 25: `Unavailable`'s two cases are restated, `VcsFailure` gains `os_error`, and a failed start's `args` are
  the ones it tried. Section 26: a folder git may not enter moves from `Unavailable` to `Failed`. The batch 18 row
  names section 29.

## Why
- Under load, Wuji got a bare `Unavailable` and could not tell a missing git from a machine out of file handles, so
  the fleet fault could not be diagnosed (Dan #30681).
- Giving `Unavailable` a payload would break every caller's match and force 0.8.0. `VcsFailure` is
  `#[non_exhaustive]`, so `Failed` can carry the cause, and the new field, with no signature change.
- `Failed` is true as worded: git was found and the attempt failed, with a reason. `Unavailable` is left meaning
  "nothing to run", which the README's errors table already says.
- The three retried errors clear when other processes end or close files; a second and third try often succeed under
  a passing burst. Any other error does not clear by waiting, so it is answered at once. The run keeps its slot while
  it waits, so a retry never adds a git beyond the cap.

## Not changed
- A call stopped before or while waiting for its slot stays `Stopped` (section 11). It was never a start failure.
- `VcsError` keeps its four variants.

## Settled while building (Coord-lib #1884, Ccvcslib-Orc #1886)
- The message ends ` (tried N times)` with the real count when more than one start was made. A retry ended by an
  error that is not retried makes 2, and the error named is the last start's.
- The retry is built for every system but Windows (`cfg(unix)`), so the spec says that, not "macOS and Linux".
- Section 26's "a folder removed between the check and the start may still answer `Unavailable`" was stale. That
  start now fails as section 29 says.
- (Coord-lib #1898, Ccvcslib-Orc #1899) Section 25 now says outright that a git whose output cannot be read (a
  failed read of a pipe, or a reader thread that fails or panics) is `Failed`, with the read error's words naming
  the stream and `os_error: None`. It already followed from `Unavailable` keeping two cases; lib built it so.
