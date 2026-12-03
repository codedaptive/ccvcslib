# ADR 0039: a stopped git's locks in the caller's repository are named, never removed

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Kong's finding against ADR 0037, through Ccvcslib-Orc.
- Replaces ADR 0037's removal rule.

## What changed in the spec

- Section 11: after a stopped run, each lock in the caller's repository that was absent before the run and is
  present now is named in `locks_left`; the library removes none. Its own temporary indexes and their locks are
  still removed. The Windows test now expects the lock kept and named.

## Why

- ADR 0037 removed such a lock when its modified time fell between the run's start and the stop. Kong showed the
  window does not prove the lock is ours: our run may have released that path before the stop, and another git may
  have taken the lock since, inside the window. Removing it would break that git's write, a worse failure than the
  stale lock.
- Nothing the library can read proves which git made a lock, so it removes none and hands the caller the exact
  paths. The caller knows whether another git works in its repository. On macOS and Linux `SIGTERM` lets git clean
  its own locks first, so usually nothing is left there.
