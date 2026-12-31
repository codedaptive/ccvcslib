<img src="docs/assets/ccvcslib-hero.png" alt="Code Chi ccvcslib. One API for version control." width="100%">

<div align="center">

# Code Chi VCS library (ccvcslib)

### Ask git a question from Rust and get a value back, not text to parse.

[Install](#install) · [First success](#first-success) · [When it fails](#when-it-fails) · [Quick start](#quick-start) · [git and ccvcslib side by side](#git-and-ccvcslib-side-by-side) ·
[What it takes off your hands](#what-it-takes-off-your-hands) · [The questions](#the-questions) · [Documentation](#documentation) ·
[Contributing](#contributing)

</div>

A tool that works on a repository has to ask git things: which files are tracked, what changed since a commit, what
a file held last week. The usual way is to start `git` yourself and read what it prints. That works until a file
name has a space in it, a branch is named `-n`, git waits for a password nobody will type, or the user's shell has
`GIT_DIR` set and your tool reads the wrong repository. Every tool that talks to git meets these one at a time, and
each fixes them in its own copy of the code.

The Code Chi VCS library (`ccvcslib`) holds those fixes once. It is for anyone writing a Rust tool that reads or
changes a git repository: a linter, a code indexer, a test runner, a harness for coding agents. Your tool asks
**questions, not git commands**. The questions are the methods of one trait, `Vcs`, each named for what a tool wants
to know: `files`, `dirty_paths`, `changed_between`, `file_at_revision`. `GitVcs` answers them. Your code holds paths,
revision ids and enums, and never sees a command line or a line of git's output.

**It works with the git you already have.** ccvcslib runs the `git` program installed on the machine and links no
git implementation. The repository stays an ordinary git repository, and every other git tool keeps working on it.

[![crates.io](https://img.shields.io/crates/v/ccvcslib?label=crates.io&color=success)](https://crates.io/crates/ccvcslib)
[![docs.rs](https://img.shields.io/docsrs/ccvcslib?label=docs.rs)](https://docs.rs/ccvcslib)
![platforms](https://img.shields.io/badge/platforms-macOS%20%28Apple%20silicon%29%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

## Getting started

### Install

You need:

- Rust 1.89 or later.
- `git` on an absolute `PATH` entry. Reads work with whatever git you have; the writes need git 2.46.0
  or later.
- macOS on Apple silicon, Linux or Windows. Intel Macs are not supported.

Add the latest release from crates.io:

```sh
cargo add ccvcslib
```

Or pin one release by its tag (a tagged version never changes). The [tags](https://github.com/codedaptive/ccvcslib/tags)
list every release, and [`CHANGELOG.md`](CHANGELOG.md) says what each one brings:

```toml
[dependencies]
ccvcslib = { git = "https://github.com/codedaptive/ccvcslib", tag = "v1.5.0" }
```

Your project depends on `ccvcslib` alone, whichever way you add it. To remove it, run `cargo remove ccvcslib`.

### First success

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

Run it on any git repository that has at least one commit:

```sh
cargo new first && cd first
cargo add ccvcslib
# put the program above in src/main.rs
cargo run -- /path/to/any/git/repository
```

It prints the folder and the full id of the commit checked out there, then exits 0:

```text
/path/to/any/git/repository is at <the 40-character commit id>
```

The same program is `examples/first_question.rs` in this repository. In a clone, run it on the clone itself:

```sh
git clone https://github.com/codedaptive/ccvcslib.git
cd ccvcslib
cargo run --example first_question -- .
```

### When it fails

Every question answers with a `Result`, and the error, `VcsError`, is one of four things. A program that returns the
error from `main`, as the one above does, prints it as `Error: <the error>` and exits 1.

- **`Unavailable`:** no `git` was found on an absolute `PATH` entry, or the library's own time limit stopped git.
  Install git, or check that `git --version` works in the shell that runs the program. For a stop, see whether git
  waits on something (a hook, a lock, the network).
- **`NotAWorkingCopy`:** the folder you named does not exist, or is not inside a git working copy. Check the folder's
  spelling, and run it on a folder that holds a repository with at least one commit.
- **`Failed(VcsFailure)`:** git ran and refused, or could not be started, or its output could not be read.
  `message` says why, in git's own words where git gave them, and `exit_status` holds git's exit code. A git that
  could not be started has a `message` that starts `git could not be started:` and the system's error number in
  `os_error`.
- **`Stopped`:** you gave the call a deadline or a cancel handle (`GitVcs::under(CallControl)`) and it ran out or was
  cancelled. `locks_left` names any lock file the stopped git left; the library removes none.

The table below is a historical example: what the program above printed on v0.7.3. The `VcsFailure` fields shown
are abbreviated, and the retry timings are those of that version.

| You see | It means | Do this |
|---|---|---|
| `Error: Unavailable` | No `git` was found on an absolute `PATH` entry, or the library's own time limit stopped git (stuck, or past its cap) | Install git, or check that `git --version` works in the shell that runs the program. For a stop, see whether git waits on something (a hook, a lock, the network). |
| `Error: NotAWorkingCopy` | The folder you named does not exist, or is not inside a git working copy | Check the folder's spelling. Run it on a folder that holds a repository, or run `git init` there. |
| `Error: Failed(VcsFailure { message: "fatal: ambiguous argument 'HEAD' ...", exit_status: Some(128), ... })` | git ran and refused. This one is a repository with no commit yet | Read `message`: it is git's own words. Make the first commit, then ask again. |
| `Error: Failed(VcsFailure { message: "git could not be started: ...", os_error: Some(24), ... })` | git was found but the system would not start it: too many open files or processes, or a folder git may not enter. `os_error` is the system's error number. On every system but Windows, `EAGAIN`, `EMFILE` and `ENFILE` are tried twice more (after 100 ms, then 400 ms), and the message then ends `(tried N times)`, N the starts made | Raise the open-files limit or wait for the load to drop, then ask again; for a folder git may not enter, fix its permissions. |

**Git too old.** The library has no error for it, and the reads have no version floor. Only the writes need git
2.46.0. Before the first write, ask `system_version` and read `meets_write_floor`:

```rust
let version = vcs.system_version(dir)?;
if !version.meets_write_floor {
    println!("git {} is older than the writes need", version.found);
}
```

### Quick start

Five questions say where a tool is and what it is looking at:

| | Question | What it answers |
|---|---|---|
| 1 | `working_copy_root(dir)` | The top of the working copy `dir` is in |
| 2 | `revision(dir)` | The revision checked out there |
| 3 | `files(dir)` | The tracked files and the untracked files |
| 4 | `dirty_paths(dir)` | The paths that differ from the last commit |
| 5 | `system_version(dir)` | Which git was found, and whether it is new enough for the writes |

In a program:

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

`GitVcs::default()` makes the thing that answers; it is small and cheap to copy, so make one wherever you need it.
Every question takes the folder to ask about first, and that folder does not have to be the top of the working
copy. Ask `system_version` once, before the first write.

The same program is in this repository. Clone it and run the program inside any git working copy:

```bash
git clone https://github.com/codedaptive/ccvcslib.git
cd ccvcslib
cargo run --example quick_start
```

### git and ccvcslib side by side

| You want to | With git, run and parse | With ccvcslib, ask |
|---|---|---|
| Find the top of the working copy | `git rev-parse --show-toplevel` | `working_copy_root` |
| Know what is checked out | `git rev-parse HEAD` | `revision` |
| Turn a name a user typed into a revision | `git rev-parse --verify <name>` | `resolve_revision` |
| List the files | `git ls-files`, then `git ls-files --others --exclude-standard` | `files` |
| See what is not committed | `git status --porcelain` | `dirty_paths`, `working_copy_changes` |
| See what changed between two commits | `git diff --name-status <a> <b>` | `changed_between` |
| Read a file as it was | `git show <rev>:<path>` | `file_at_revision`, `file_bytes_at_revision` |
| List everything a commit holds | `git ls-tree -r <rev>` | `files_at_revision` |
| Ask whether a path is ignored | `git check-ignore <path>` | `is_ignored` |
| Find where two histories meet | `git merge-base <a> <b>` | `merge_base` |
| Ask whether one commit holds another | `git merge-base --is-ancestor <a> <b>`, and read the exit code | `is_ancestor` |
| List the commits on a branch since a base | `git rev-list <base>..<tip>` | `commits_between` |
| Read a commit's author and message | `git cat-file commit <rev>` | `commit_details` |
| List the worktrees | `git worktree list --porcelain` | `sibling_working_copies` |
| List branches or tags | `git for-each-ref <prefix>` | `refs_under` |
| Move a branch, only if nobody else has | `git update-ref <ref> <new> <old>` | `move_refs` |
| See what a remote has | `git ls-remote <remote>` | `remote_refs` |
| Fetch and push | `git fetch`, `git push`, and read the refusals | `fetch_ref`, `push_refs` |
| Make a commit without touching the folder | `git commit-tree`, `git merge-tree` | `commit_tree`, `merge_trees` |
| Check git is new enough | `git --version`, and compare the numbers | `system_version` |

### Help

Every question is documented where it is declared: what it takes, what it answers and what it refuses. Read the
documentation of the release you use on [docs.rs](https://docs.rs/ccvcslib), or build it for your own copy:

```bash
cargo doc --open
```

## What it takes off your hands

Each of these removes something that goes wrong when a tool runs git by hand.

- **Parsing git's output.** `changed_between` answers a list of paths, each `Added`, `Changed` or `Deleted`. You
  match on an enum. You never split a line of `git diff` on tabs.
- **File names that break parsers.** Paths are read from git separated by NUL bytes, so a space or a line break in
  a file name is one path, not two.
- **Guessing what an error meant.** The four errors above are the only ones. You never search error text for
  "not a git repository".
- **Names that git reads as options.** A revision or path beginning with `-` could be taken by git as a flag. Such
  a name either gets "nothing there" without git being run, or is passed so that git can only read it as a name.
- **A git that hangs.** Most reads have the library's own time limit, so a stuck git answers `Unavailable` instead of
  waiting forever. Git's terminal password prompt is turned off, so nothing waits on a terminal that is not there.
  Any call, a network one included, can also run under a deadline and a cancel handle you choose
  (`GitVcs::under(CallControl)`). A call that is stopped ends git with its whole process group and answers
  `VcsError::Stopped`, which names every lock file the stopped git left in your repository.
- **The wrong git, or the wrong repository.** The library runs the `git` found on absolute `PATH` entries only, so a program named `git` inside the repository being read is never run. Variables such as `GIT_DIR` that
  would point git somewhere else are removed before each call.
- **Two writers overwriting each other.** A ref moves only if it still has the value you expected. If it does not,
  nothing moves and you are told which ref was stale.
- **Commit hooks that run when you did not ask.** Staging and committing turn every git hook off. One commit,
  `commit_with_hooks`, runs the repository's pre-commit and commit-msg hooks, and only those, and commits what the
  pre-commit hook staged, as git does.
- **Too many git processes at once.** However many tools and threads ask, the library caps how many git processes
  it starts at a time for each user.

### Answers you can match on

`what_changed` asks which paths differ between two revisions, who made the later commit, and how long one file was
at each. Nothing in it reads git's text.

```rust
for change in vcs.changed_between(dir, &from, &to)? {
    match change.kind {
        ChangeKind::Added => println!("  added    {}", change.path),
        ChangeKind::Changed => println!("  changed  {}", change.path),
        ChangeKind::Deleted => println!("  deleted  {}", change.path),
        ChangeKind::Renamed { from } => println!("  renamed  {from} -> {}", change.path),
    }
}
```

<img src="docs/assets/term-what-changed.svg" alt="The what_changed example: one commit's subject and author, five paths marked changed, deleted or added, and the line count of README.md at each revision." width="720">

`changed_between` reports a moved file as a delete and an add, as above. `changes` is the question that follows
renames.

```bash
cargo run --example what_changed -- HEAD~1 HEAD
```

### A plain answer when there is none

`refusals` asks five things that have no ordinary answer: a folder outside any working copy, a revision and a path
that begin with `-`, a commit id that is too short, and the version of git. Each comes back as a value your code can
act on. The two names that begin with `-` never reach git as options.

```rust
match vcs.working_copy_root(&outside) {
    Err(VcsError::NotAWorkingCopy) => println!("{}: not a working copy", outside.display()),
    Ok(root) => println!("{}: in the working copy {}", outside.display(), root.display()),
    Err(other) => return Err(other),
}
```

<img src="docs/assets/term-refusals.svg" alt="The refusals example: /tmp is not a working copy, a revision and a path beginning with a dash get no answer, a short commit id is refused as not a revision id, and git 2.56.0 is new enough for the writes." width="720">

```bash
cargo run --example refusals -- /tmp
```

### Writes that cannot overwrite someone else's

`guarded_move` makes a ref, saying it must not exist yet. A second writer who believes the same thing is now wrong:
nothing moves, and the answer names the stale ref. Several refs can move in one call, and then all move or none
does.

```rust
let make = [RefMove { name: NAME.to_string(), expected: Expected::MustNotExist, new: Some(head.clone()) }];
match vcs.move_refs(dir, &make, None)? {
    MoveRefsOutcome::Moved => println!("moved"),
    MoveRefsOutcome::Stale { name } => println!("nothing moved, {name} was not as expected"),
}
```

<img src="docs/assets/term-guarded-move.svg" alt="The guarded_move example: the first writer's move succeeds, the second writer's does not and is told refs/demo/pointer was not as expected, and the ref is then removed by naming the value it holds." width="809">

```bash
cargo run --example guarded_move
```

### Knowing when to look again

A tool that keeps an answer, such as a code indexer, needs to know when the answer may have changed. Some questions
answer the files to watch for that: `head_watch_paths` for a move of HEAD, `sparse_watch_paths` for a change to a
working copy's sparse set, and `lineage_watch_paths` for a change to a folder's lineage. The first two read files
only and run no git. An indexer reads `sparse_patterns` once, watches the paths `sparse_watch_paths` gives, and asks both again
after any change.

## The questions

ccvcslib is a library, so it has no commands of its own. Its surface is the methods of `Vcs`, documented on
[docs.rs](https://docs.rs/ccvcslib). These are the main groups:

| Group | Some of the questions |
|---|---|
| Where am I | `working_copy_root`, `own_repository`, `shared_store`, `sibling_working_copies`, `checked_out` |
| Revisions | `revision`, `resolve_revision`, `merge_base`, `is_ancestor`, `commits_between`, `commit_details` |
| Files | `files`, `files_at_revision`, `file_at_revision`, `file_bytes_at_revision`, `tracked_entries` |
| Changes | `dirty_paths`, `changed_between`, `changes`, `uncommitted_paths`, `uncommitted_diff`, `added_lines` |
| Ignore rules | `is_ignored`, `ignored_folders`, `ignore_rule_files` |
| Refs and remotes | `ref_value`, `refs_under`, `remote_refs`, `move_refs`, `fetch_ref`, `push_refs`, `push_refs_atomic` |
| Commits and trees | `stage_all`, `commit_index`, `commit_with_hooks`, `commit_tree`, `commit_tree_signed_if_configured`, `merge_trees`, `replay_onto` |
| The index and objects | `index_entries`, `write_blob`, `tree_of_entries`, `commit_signature` |
| Working copies | `make_working_copy_at`, `set_index`, `move_working_copy`, `choose_paths`, `remove_working_copy` |
| The system | `system_version`, `config_origin`, `can_replay`, `pack_store` |

Beyond the groups above:

- **Stored objects:** `stored_contents`, and `stored_contents_up_to`, which reads at most a given number of bytes of
  each object.
- **Sparse working copies:** `is_sparse`, `sparse_patterns`, `sparse_leaves_out`, `sparse_watch_paths`, and
  `sparse_off`, which makes a working copy whole.
- **Lineage:** `lineage`, `lineage_along`, `lineage_watch_paths`.
- **More file and ignore-rule questions:** `tracks_path`, `folder_ignored_files`, `folder_ignored_folders`.

`Vcs` is the union of five smaller traits: `VcsReads`, `VcsWrites`, `VcsWorkingCopies`, `VcsRemotes` and `VcsHooks`.
Every `Vcs` (so `GitVcs`) is each of them. Code that needs only one kind of question bounds on that trait
(`fn f(vcs: &impl VcsReads)`), and a test double implements just that trait: every method defaults to `Unavailable`.
Where you call a method on a concrete `GitVcs`, import `Vcs` or a capability trait, not both: rustc cannot tell which
trait's method you mean (E0034).

Things to know before you call them:

- **Check the version before the first write.** Ask `system_version` once and read `meets_write_floor`.
- **Most reads are bounded; long work is not, unless you bound it.** Copies, writes, network calls and a few long
  reads take as long as they need; give one a deadline with `GitVcs::under(CallControl)` to stop it sooner.
- **Revisions are full ids.** Most questions take the id a revision has, not a name. `resolve_revision` turns a
  name into one.

## What ccvcslib is not

- **Not an implementation of git.** It needs the `git` program on the machine. Most questions run it; a few answer
  from git's own files, such as the sparse-checkout file, without running it.
- **Not a way to run any git command.** No public function runs a git command of the caller's choosing. A
  question the library does not have is a question to add.
- **Not a workflow.** It never decides how a team uses version control. Which branch to land on, when to rebase
  and what may be pushed are the caller's decisions.
- **Not a sandbox.** Git reads the repository's config and the user's config as usual. See
  [`SECURITY.md`](SECURITY.md) for what the design guarantees and what it does not.

## Where the ideas come from

ccvcslib is a Rust crate, and little in it is new:

- **Git's own plumbing.** Git has commands and output formats made for programs rather than people: fields
  separated by NUL bytes, status codes that do not change between versions. The library uses those and nothing
  else.
- **Compare-and-swap on refs.** Git can move a ref only if it still holds an expected value. `move_refs` always
  asks it to.
- **An interface apart from the system behind it.** The questions say nothing that is particular to git, so another
  version-control system could answer the same trait. Git is the only one that does.

## How it fits Code Chi

[Code Chi](https://code-chi.ai) is a suite of small tools for teams of AI coding agents working on one large
repository, each with one job. Each one that needs version control asks through this library.

| Tool | Program | What it does |
|---|---|---|
| [Code Chi Ting](https://github.com/codedaptive/ting) | `ccting` | Reads the code and graphs it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | `cctao` | Checks the code for lint against standards |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Proves the code via tests and receipts |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | `ccwuji` | Keeps agents apart and lands their work in plain git |
| [Code Chi Xiu](https://github.com/codedaptive/xiu) | `ccxiu` | Makes global deterministic code changes |
| [Code Chi Dan](https://github.com/codedaptive/dan) | `ccdan` | Runs a standing team of agents |
| **Code Chi VCS library** | `ccvcslib` | **Answers every tool's version-control questions** |

Works with [MOOT](https://github.com/codedaptive/mootx01-ce).

You do not need the rest of the suite to use ccvcslib. It is an ordinary Rust crate: your project adds `ccvcslib`
and nothing else.

## Related work

- **[git2](https://github.com/rust-lang/git2-rs)** binds libgit2, an implementation of git in C. It gives a
  program git's objects, refs and index to work with directly, with no git program on the machine.
- **[gitoxide](https://github.com/GitoxideLabs/gitoxide)** is an implementation of git in Rust, with the same
  reach.
- **Running `git` yourself** with `std::process::Command` is where most tools start.

git2 and gitoxide are git, as a library. ccvcslib is smaller in aim: it runs the git that is installed and offers
the questions a tool asks, with the parsing, the limits and the safety rules written once and tested against real
git.

## What is in this repository

The repository is a Cargo workspace of seven crates. `ccvcslib`, at the top, is the one a tool adds; its `src/`
re-exports the public questions and types. The six layer crates under `crates/` are published beside it and are
reached through it: `ccvcslib-data` (the types), `ccvcslib-text`, `ccvcslib-api` (the `Vcs` traits),
`ccvcslib-run-api`, `ccvcslib-git-run` and `ccvcslib-questions`.

| Path | What |
|---|---|
| `src/` | The crate: one public symbol per file, its unit tests in a `*_tests.rs` sibling |
| `tests/` | Integration tests that run real git in temporary repositories |
| `examples/` | `first_question.rs`, `quick_start.rs`, `what_changed.rs`, `refusals.rs`, `guarded_move.rs`: the programs shown above |
| `docs/` | [`docs/README.md`](docs/README.md), the documentation index; the third-party licences; this page's pictures |
| `scripts/check-public.sh` | A release check: no private names, paths or secrets in the tree |

### The tests

Source files have their unit tests beside them. The integration tests run the real `git` on your machine in throwaway
repositories in a temporary folder, and remove them: they cover each question's answers and refusals, the writes and
their guards, deadlines and cancellation, the process cap, signing, hooks, sparse working copies and worktrees. The
ssh signing tests need `ssh-keygen`; on a system without it they return early.

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Documentation

- [docs.rs/ccvcslib](https://docs.rs/ccvcslib): every question and type, for each release.
- [`docs/README.md`](docs/README.md): where each topic is documented.
- [`AI_START_HERE.md`](AI_START_HERE.md) and [`llms.txt`](llms.txt): for AI readers.
- [`CHANGELOG.md`](CHANGELOG.md): what each version brings.

## Security

A tool trusts ccvcslib to run the real git, to pass names and paths to git as data, and to answer about the
repository it was asked about. [`SECURITY.md`](SECURITY.md) says what the design guarantees, what it does not
defend against, and how to report a vulnerability privately.

## Contributing

Fresh clone to a passing build:

```sh
git clone https://github.com/codedaptive/ccvcslib.git
cd ccvcslib
cargo build
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

`cargo test` needs `git` on your `PATH`. To send a change, fork the repository, make your change on a branch with its
tests, run the three commands above, and open a pull request. For a large change, open an issue first.
[`CONTRIBUTING.md`](CONTRIBUTING.md) has the house rules.

## License

MIT; see [`LICENSE`](LICENSE).
