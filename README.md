<img src="docs/assets/ccvcslib-hero.png" alt="Code Chi VCS: one library for every tool that talks to git. The foundation under the Code Chi tools." width="100%">

<div align="center">

# Code Chi VCS library (ccvcslib)

### One Rust library for the questions a tool asks of version control.

</div>

Every tool that works on a repository has to ask git something: which files are tracked, what changed, what a file
held at a revision. Each tool ends up with its own copy of the command lines, the output parsing and the platform
differences. A fix in one copy never reaches the others.

The Code Chi VCS library keeps all of that in one place. A tool asks a question in plain words and gets back plain
values. The library runs git, reads the answer and handles the differences between macOS, Linux and Windows. Git is
the only system behind it today.

[![release](https://img.shields.io/github/v/release/codedaptive/ccvcslib?include_prereleases&label=release&color=success)](https://github.com/codedaptive/ccvcslib/releases)
![platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

## What it is

- **A set of questions.** The trait `Vcs` holds them, each named for what a tool asks (the files tracked at a
  revision, a file's bytes at a revision, the root of the working copy), not after a git command.
- **One set of answers.** `GitVcs` answers each question by running git.
- **Plain values in and out.** Public functions take and return paths, strings, revision ids and lists.
- **Git and nothing else.** The library runs git only, and no public function runs a git command of the caller's
  choosing.
- **The same on every platform.** It behaves the same on macOS, Linux and Windows.

It never decides how a team uses version control. It answers questions and makes the low-level changes it is asked to
make.

## Install

You need Rust 1.89 or later, and git on an absolute `PATH` entry. The writes need git 2.46.0 or later.

Pin a tag in your `Cargo.toml`. A tagged version never changes.

```toml
[dependencies]
ccvcslib = { git = "https://github.com/codedaptive/ccvcslib", tag = "v0.4.1" }
```

## Quick start

```rust
use ccvcslib::{GitVcs, Vcs, VcsError};
use std::path::Path;

fn main() -> Result<(), VcsError> {
    let vcs = GitVcs::default();
    let dir = Path::new(".");

    let root = vcs.working_copy_root(dir)?;
    let head = vcs.revision(dir)?;
    println!("working copy {} at {}", root.display(), head.0);

    let files = vcs.files(dir)?;
    println!("{} tracked, {} untracked", files.tracked.len(), files.untracked.len());
    for path in vcs.dirty_paths(dir)? {
        println!("changed: {path}");
    }

    let version = vcs.system_version(dir)?;
    if !version.meets_write_floor {
        println!("git {} is older than the writes need", version.found);
    }
    Ok(())
}
```

The same program is `examples/quick_start.rs`. Run it inside any git working copy:

```bash
cargo run --example quick_start
```

Every question answers with a `Result`. The error says which of three things happened: the folder is not in a working
copy (`NotAWorkingCopy`), git could not be run (`Unavailable`), or git ran and failed (`Failed`, with git's message).

## The questions

ccvcslib is a library, so it has no commands of its own. Its surface is the methods of `Vcs`. These are the main
groups; `src/vcs.rs` documents every one.

| Group | Some of the questions |
|---|---|
| Where am I | `working_copy_root`, `own_repository`, `shared_store`, `sibling_working_copies`, `checked_out` |
| Revisions | `revision`, `resolve_revision`, `merge_base`, `is_ancestor`, `commits_between`, `commit_details` |
| Files | `files`, `files_at_revision`, `file_at_revision`, `file_bytes_at_revision`, `tracked_entries` |
| Changes | `dirty_paths`, `changed_between`, `uncommitted_paths`, `uncommitted_diff`, `added_lines` |
| Ignore rules | `is_ignored`, `ignored_folders`, `ignore_rule_files` |
| Refs and remotes | `ref_value`, `refs_under`, `remote_refs`, `move_refs`, `fetch_ref`, `push_refs` |
| Commits and trees | `stage_all`, `commit_index`, `commit_with_hooks`, `commit_tree`, `merge_trees`, `replay_onto` |
| Working copies | `make_working_copy_at`, `set_index`, `move_working_copy`, `choose_paths`, `remove_working_copy` |
| The system | `system_version`, `can_replay`, `pack_store` |

Things to know before you call them:

- **Check the version before the first write.** Ask `system_version` once and read `meets_write_floor`.
- **Reads are bounded.** A read stops after 10 seconds without progress, or 60 seconds in all. Copies, writes and
  network calls take as long as they need.
- **Git processes are capped.** At most `min(CPUs, 8)` git processes started by the library run at once for each user.

## How it fits Code Chi

Code Chi is a family of tools for teams of coding agents working in one repository. Each tool does one job, and each
one that needs version control asks through this library.

| Tool | Command | What it does |
|---|---|---|
| Code Chi Dan | `ccdan` | Holds the team, its workflow and its orchestration |
| Code Chi Ting | `ccting` | Reads and inspects the codebase |
| Code Chi Tao | `cctao` | Checks and hardens code against rules |
| Code Chi Jin | `ccjin` | Proves code holds by running tests and builds |
| Code Chi Wuji | `ccwuji` | Joins agents' work into one clean git history |
| Code Chi Xiu | `ccxiu` | Changes code by symbol: edit, rename, move, inline, delete |
| **Code Chi VCS library** | `ccvcslib` | **Answers every tool's version-control questions (this repository)** |

You do not need the rest of the family to use ccvcslib. It is an ordinary Rust crate with one dependency.

## What is in this repository

| Path | What |
|---|---|
| `src/` | the crate: one public symbol per file, its unit tests in a `*_tests.rs` sibling |
| `tests/` | integration tests that run real git in temporary repositories |
| `examples/` | `quick_start.rs`, the program above |
| `docs/` | the documentation index and the third-party licences |
| `scripts/check-public.sh` | a release check: no private names, paths or secrets in the tree |

## Tests

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

The tests that run git make a throwaway repository in a temporary folder and remove it. The tests run on macOS and
Linux. On Windows the library builds, but its tests are not run there yet, so the cap on git processes is untested on
Windows.

## Documentation

[`docs/README.md`](docs/README.md) is the documentation front door. [`CHANGELOG.md`](CHANGELOG.md) lists what each
version brings.

## Security

To report a vulnerability, see [`SECURITY.md`](SECURITY.md). Please do not open a public issue for one.

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md).

## License

MIT; see `LICENSE`.
