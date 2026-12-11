# ccvcslib: start here (for AI readers)

One path, the same as in [`README.md`](README.md): get it, first success, what to do when it fails, why try it, how to
contribute. Every command below was run on v0.7.1, and the program's answers are checked on v0.7.2 by the test
suite.

## Install

You need Rust 1.89 or later and `git` on an absolute `PATH` entry. Reads work with whatever git you have; the
writes need git 2.46.0 or later.

```sh
cargo add ccvcslib
```

That adds `ccvcslib = "0.7.3"` to your `Cargo.toml`. To pin a tag instead (a tagged version never changes):

```toml
[dependencies]
ccvcslib = { git = "https://github.com/codedaptive/ccvcslib", tag = "v0.7.3" }
```

To remove it, run `cargo remove ccvcslib`.

**Platforms.** ccvcslib is written for macOS, Linux and Windows: no Unix-only call is without its Windows form.
v0.7.2's whole test suite passes on all three: on macOS 27.3 with git 2.56.0 and on Ubuntu 24.04 (WSL2) with git
2.56.1, 769 tests (432 unit, 337 integration); on native Windows with Git for Windows 2.56.1, 666 tests (393 unit, 273
integration). Windows runs fewer because some tests make what Windows cannot hold, such as a file name with a `*` or
`\` in it; each says why in the test. Each tag is cut after the whole suite and the lint pass on macOS.

## First success in five minutes

Make a project, add the library, and put this in `src/main.rs`. It asks one question: which revision is checked out.

```rust
use ccvcslib::{GitVcs, Vcs, VcsError};
use std::path::PathBuf;

fn main() -> Result<(), VcsError> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let head = GitVcs::default().revision(&dir)?;
    println!("{} is at {}", dir.display(), head.0);
    Ok(())
}
```

```sh
cargo new first && cd first
cargo add ccvcslib
# put the program above in src/main.rs
cargo run -- /path/to/any/git/repository
```

The same program is `examples/first_question.rs` in this repository. In a clone, run it on the clone itself:

```sh
git clone https://github.com/codedaptive/ccvcslib.git
cd ccvcslib
cargo run --example first_question -- .
```

It prints the folder and the full 40-character id of the commit checked out there, then exits 0:

```text
. is at b71aa34ac00f4278f4dcd94023984e2e1b64b447
```

(Your id will differ from this one, which is the commit the library's own tree was at when this was run.)

## When it fails

Every question answers with a `Result`. A program that returns the error from `main`, as the one above does, prints
it as `Error: <the error>` and exits 1. The first three below are what the program above answers on v0.7.3;
`tests/vcs/first_question_example.rs` checks the second and third against real git:

| You see | It means | Do this |
|---|---|---|
| `Error: Unavailable` | No `git` was found on an absolute `PATH` entry, or the library's own time limit stopped git (stuck, or past its cap) | Install git, or check that `git --version` works in the shell that runs the program. For a stop, see whether git waits on something (a hook, a lock, the network). |
| `Error: NotAWorkingCopy` | The folder you named does not exist, or is not inside a git working copy | Check the folder's spelling. Run it on a folder that holds a repository, or run `git init` there. |
| `Error: Failed(VcsFailure { message: "fatal: ambiguous argument 'HEAD' ...", exit_status: Some(128), ... })` | git ran and refused. This one is a repository with no commit yet | Read `message`: it is git's own words. Make the first commit, then ask again. |
| `Error: Failed(VcsFailure { message: "git could not be started: ...", os_error: Some(24), ... })` | git was found but the system would not start it: too many open files or processes, or a folder git may not enter. `os_error` is the system's error number. On every system but Windows, `EAGAIN`, `EMFILE` and `ENFILE` are tried twice more (after 100 ms, then 400 ms), and the message then ends `(tried N times)`, N the starts made | Raise the open-files limit or wait for the load to drop, then ask again; for a folder git may not enter, fix its permissions. |

`VcsError::Stopped` is the last. You see it only if you gave the call a deadline or a cancel handle
(`GitVcs::under(CallControl)`) and it ran out or was cancelled. Read the repository's state before you ask again,
because git may have written before it stopped.

**Git too old.** The library has no error for it, and the reads have no version floor. Only the writes need git 2.46.0.
Before the first write, ask `system_version` and read `meets_write_floor`:

```rust
let version = vcs.system_version(dir)?;
if !version.meets_write_floor {
    println!("git {} is older than the writes need", version.found);
}
```

## Why try it

`cargo test` on v0.7.3 runs 448 unit tests and 355 integration tests, 803 in all, and all pass. The integration tests
run real git in temporary repositories and remove them. Receipt: `cargo test` on 2026-12-11 with git 2.56.0 on macOS,
`test result: ok. 448 passed`, `test result: ok. 1 passed` (`tests/global_hooks.rs`) and
`test result: ok. 354 passed; 1 ignored`; the ignored one is a helper that the process-cap tests start in a child
process. On v0.7.2, 769 passed on Ubuntu and 666 on native Windows (see Platforms). Run it yourself and read the same
lines.

## Contributing

Fresh clone to a passing build:

```sh
git clone https://github.com/codedaptive/ccvcslib.git
cd ccvcslib
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
```

`cargo test` needs `git` on your `PATH` and takes under a minute. A pull request carries its tests; for a large change
open an issue first. House rules: [`CONTRIBUTING.md`](CONTRIBUTING.md).
