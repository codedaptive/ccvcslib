# ADR 0037: what removes the lock files a stopped git leaves

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Kong's finding through Ccvcslib-Orc, 2026-12-02; revised the same day on Kong's second finding.

## What changed in the spec

- Section 11: the error is `VcsError::Stopped { stop, locks_left }`. The library removes its own temporary indexes
  and their locks. In the caller's repository it removes a lock file of a stopped run only when the lock was absent
  before that run, is present after it, and was last written between the run's start and the stop; any other lock
  it saw from that run is named in `locks_left` and left alone.

## Why

- Kong found that a git killed on Windows (and on macOS and Linux after `SIGTERM` fails) leaves `index.lock` or a
  ref's `.lock`, so the next write fails: the deadline would trade a hang for a broken repository. Under Bob's rule
  the promise is kept: the library cleans up what its stopped git made.
- Git makes a lock only when none exists and keeps it until it is done, so a lock absent before our run and present
  after it is ours unless another git took it after ours had finished with that path; the modified-time window
  excludes that case. What the library cannot show is ours it never deletes, since deleting a live git's lock
  would corrupt that git's write; it names it so the caller can decide.
- Ccvcslib-Orc's recommendation, made concrete.
