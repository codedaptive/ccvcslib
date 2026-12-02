# Changelog

Versions are `major.minor.patch`, and each release is a tag `v<version>`. A tagged version never changes.

## 0.4.1 — 2026-11-29

**The first public release of the Code Chi VCS library.**

What arrives:

- The trait `Vcs`, a set of version-control questions named for what a tool asks, and `GitVcs`, which answers each
  one by running git.
- Reads: the working copy's root and stores, tracked and untracked files, the files and bytes a revision holds,
  changes between revisions, uncommitted changes, ignore rules, nested repositories, refs, remote refs and commit
  details.
- Writes, which need git 2.46.0 or later (ask `system_version` and read `meets_write_floor`): staging and committing
  with or without hooks, building trees and commits, merging trees, replaying commits, moving refs, setting the
  index, making and moving working copies, fetching and pushing refs.
- Safety: git is found on absolute `PATH` entries only, names beginning with `-` are never read as options, and
  inherited git variables cannot point a call at another repository.
- Limits: reads stop after 10 seconds without progress or 60 seconds in all, and at most `min(CPUs, 8)` git processes
  started by the library run at once for each user.

To use it, pin the tag `v0.4.1` in your `Cargo.toml`, as the README shows.
