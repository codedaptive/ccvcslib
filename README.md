<div align="center">

# Code Chi VCS library (ccvcslib)

### One Rust library for the questions a tool asks of version control.

</div>

Tools that read git each end up with their own copy of the command lines, the output parsing and the platform
differences. The Code Chi VCS library, ccvcslib, keeps them in one place. It is the one Rust library through which
every Code Chi tool asks its questions of version control and makes its low-level changes to it. Git is the only
system behind it today.

[![release](https://img.shields.io/github/v/release/codedaptive/ccvcslib?label=release&color=success)](https://github.com/codedaptive/ccvcslib/releases)
![platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

- The questions are the trait `Vcs`, named for what a tool asks (the files tracked at a revision, a file's bytes at a
  revision, the root of the working copy), not after git commands. `GitVcs` answers each one.
- Public functions take and return plain values: paths, strings, revision ids, lists.
- It works the same on macOS, Linux and Windows.
- It runs git and nothing else. No public function runs an arbitrary git command.

## Prerequisites

- Rust 1.89 or later
- git on an absolute `PATH` entry; the writes need git 2.46.0 or later

## Add it to a project

Pin a tag in your `Cargo.toml`. A tagged version never changes.

```toml
[dependencies]
ccvcslib = { git = "https://github.com/codedaptive/ccvcslib", tag = "v0.4.1" }
```

Ask `system_version` once and check `meets_write_floor` before the first write. At most `min(CPUs, 8)` git processes
started by the library run at once for each user.

## What is in this repository

| Path | What |
|---|---|
| `src/` | the crate: one public symbol per file, its unit tests in a `*_tests.rs` sibling |
| `tests/` | integration tests that run real git in temporary repositories |
| `scripts/check-public.sh` | a release check: no private names, paths or secrets in the tree |
| `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`, `NOTICE` | release notes, how to contribute, how to report a vulnerability, third-party notices |

## Tests

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

The tests that run git make a throwaway repository in a temporary folder and remove it. The tests run on macOS and
Linux. On Windows the library builds, but its tests are not run there yet, so the cap on git processes is untested on
Windows.

## License

MIT; see `LICENSE`.
