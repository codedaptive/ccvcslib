# Changelog

Versions are `major.minor.patch`, and each release is a tag `v<version>`. A tagged version never changes. From
1.0.0 on, a release with a new feature moves the second number (1.1.0) and a release with only bug fixes moves the
third (1.1.1); the first number stays 1.

## 1.5.0 — 2026-12-23

**The paths to watch for a change to a working copy's sparse set.**

What changes:

- New question `sparse_watch_paths(dir)` (question 98, spec section 44), on `VcsReads` and `Vcs`. It answers the
  paths whose change can change `sparse_patterns(dir)` or `is_sparse(dir)`, in this order: the own
  `info/sparse-checkout` (or its nearest existing folder), the own `index` (or the own git dir), the common `config`
  and the own `config.worktree` where they exist. Every path given exists; it runs no git.
- No existing signature changes.

## 1.4.0 — 2026-12-22

**A working copy's whole sparse set, in the order its file holds it.**

What changes:

- New question `sparse_patterns(dir)` (question 97, spec section 43), on `VcsReads` and `Vcs`. It answers
  `SparsePatterns { patterns, cone }`, a new type in `ccvcslib-data`.
  - `patterns` are the patterns git keeps from the working copy's own `info/sparse-checkout`, in file order, never
    sorted. A cone file gives its full patterns, not its folders. With no file there, the list is empty.
  - `cone` is `core.sparseCheckoutCone` as git reads it in `dir`, `config.worktree` included. Unset means false.
- No existing signature changes.

## 1.3.1 — 2026-12-22

**A path starting with `-` is read like any other path at a revision.**

What changes:

- `file_at_revision` (question 12) and `file_bytes_at_revision` (question 17) ask git for a path starting with `-`
  as they ask for any path, instead of answering None without running git. Git reads `<revision>:./<path>` as one
  object name, so such a path gets every path's answers: its text or bytes, None when the revision has nothing
  there, and git's own error as `Failed`, as in a partial clone missing that path's objects (spec section 1, rule 4).
- Signatures are unchanged.

## 1.3.0 — 2026-12-22

**Paths as stored in a revision's listing, and the first bytes of stored objects.**

What changes:

- `files_at_revision` (question 13) answers every entry whatever bytes its name holds. `RevisionEntry::path_bytes()`
  gives the path exactly as the revision stores it. For a name that is not UTF-8, `path` holds the name as text with
  each invalid sequence replaced by U+FFFD; one such name no longer makes the whole listing `Failed` (spec section 42).
- New question 96 `stored_contents_up_to(dir, ids, max_bytes)` answers each object's first `max_bytes` bytes, holding
  no more than that of any object, whatever its size (spec section 42).
- Existing signatures are unchanged.

## 1.2.0 — 2026-12-22

**A folder's lineage, sizes on a revision's files, and the library split into seven layer crates.**

What changes:

- New questions 93 `lineage`, 93a `lineage_along` and 93b `lineage_watch_paths` answer a folder's layers from the
  origin down: each layer's branch, tip, base and the paths that differ from the layer above, or `Flat` for a folder
  no repository holds (spec section 39).
- `files_at_revision` (question 13) gives each file and link entry its stored size, read through
  `RevisionEntry::size()`; a nested repository's is `None` (spec section 40).
- The library is a workspace of seven crates: `ccvcslib-data`, `-text`, `-api`, `-run-api`, `-git-run`,
  `-questions` and `ccvcslib`. Callers keep using `ccvcslib` alone: its public paths, types and behaviour do not
  change (spec section 38).
- Question 57 keeps `base`'s value outside a partial copy's cone, as in 1.0.7 and 1.1.0.
- Existing signatures are unchanged.

## 1.1.0 — 2026-12-19

**Pushes that also answer what the remote printed, and a hook that keeps the caller's identity.**

What changes:

- New question 69b `push_refs_with_messages` and 69c `push_refs_atomic_with_messages` answer a `PushReport`: the
  per-ref `outcomes` that 69 and 69a answer, and beside them `remote_messages`, the lines the remote printed for the
  whole push, in order and not tied to any ref (spec section 36).
- `GitEnvPolicy::Hook` keeps the caller's four identity variables (`GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`,
  `GIT_COMMITTER_NAME`, `GIT_COMMITTER_EMAIL`) beside `GIT_EXEC_PATH`; dates and every other `GIT_*` are still
  removed (spec section 37).
- Every test declares its level; the git 2.46.0 floor tests run only on the floor build and fail on any other git.
- Question 57 keeps `base`'s value outside a partial copy's cone, as in 1.0.7.
- Existing signatures are unchanged.

## 1.0.7 — 2026-12-21

**`files_as_tree` keeps `base`'s value for every entry outside a partial copy's cone, on disk or not.**

What changes:

- Question 57, in a partial copy, keeps `base`'s mode and id for every entry `base` holds outside the cone, whether
  or not its file is on disk. Before, a file on disk over such an entry was taken, so a save could record that
  file's content instead of `base`'s (spec q57 and section 41).
- A new file outside the cone at a path `base` lacks is still taken; a new file below a path `base` holds as a file
  outside the cone is not.
- It moves no ref and writes no index, as before. No signature changes.

## 1.0.6 — 2026-12-12

**`move_working_copy` refuses, naming the file, when the move would remove an untracked file.**

What changes:

- Question 62 answers `Refused` with the path when an untracked, not ignored file sits at a path the move removes
  (git's `would be removed by merge.`). It answered an error before. Nothing is changed: the file keeps its bytes,
  and the index and files stay as they were.
- No signature changes.

## 1.0.5 — 2026-12-12

**`refs_under`'s `git for-each-ref` is no longer stopped by the 60 s limit.**

What changes:

- Question 32's `for-each-ref` runs with no time limit: in a repository with about 20,000 loose refs under heavy
  load it could still be working at 60 s and was stopped. It only reads; a caller's deadline or cancel still stops
  it.
- No signature changes.

## 1.0.4 — 2026-12-12

**`refs_under`'s `git for-each-ref` is never stopped as stuck.**

What changes:

- Question 32's `for-each-ref` is never taken as stuck: under heavy load it can wait on the disk for more than 10 s
  with no output, no running thread and no cpu growth, and was stopped as stuck. The 60 s total limit still applies.
- No signature changes.

## 1.0.3 — 2026-12-12

**`replay_onto`'s replay is no longer stopped by the 60 s limit.**

What changes:

- Question 56's `git replay` runs with no time limit: under heavy load a replay of a few commits could pass the 60 s
  total limit and answer `Unavailable`. It writes only objects and moves no ref; a caller's deadline or cancel still
  stops it. Its `replay -h` probe keeps its limits.
- No signature changes.

## 1.0.2 — 2026-12-12

**The `add` inside taking a working copy's files as a tree is no longer stopped by the 60 s limit.**

What changes:

- `files_as_tree`'s `add --sparse -A` runs with no time limit: over a large partial working copy it could pass the
  60 s total limit and answer `Unavailable`. It writes only a private temporary index, removed on every return.
  Its `read-tree` and `write-tree` keep the 60 s total limit.
- No signature changes.

## 1.0.1 — 2026-12-12

**A busy machine no longer stops a healthy git as stuck.**

What changes:

- A bounded git is working when it wrote output (stdout or stderr) since the last look, as well as when a thread of
  it is running or its cpu time grew; it is stuck only when none of the three holds. Under heavy load a git that
  prints but gets little cpu is no longer stopped after 10 s.
- `replay_onto`'s replay is never taken as stuck: only the 60 s total limit applies to it. Its `replay -h` probe
  keeps the stuck limit.
- No signature changes.

## 1.0.0 — 2026-12-11

**The spec is built: ccvcslib releases as 1.0.0.**

What changes:

- No code changes from 0.7.3: the same questions, answers and signatures.
- `SECURITY.md` names GitHub's private vulnerability reporting and a disclosure timeline.
- Cargo's `^0.7` does not take 1.0.0: a tool on `ccvcslib = "0.7"` moves its pin to `"1.0"` (or the tag `v1.0.0`).

## 0.7.3 — 2026-12-11

**Commits signed as git's configuration says, a setting's scope and file, and why git could not be started.**

What changes:

- `commit_tree_signed_if_configured` (`VcsWrites`) and `commit_with_hooks_signed_if_configured` (`VcsHooks`): the
  commits of `commit_tree` and `commit_with_hooks`, signed when `commit.gpgSign` is true, with the key, format and
  program `git commit` would use. The signing git runs with no terminal, so a key that needs a passphrase typed
  there fails rather than waiting. A signer that waits some other way (a graphical passphrase window, a hardware
  key's touch) is stopped at the 60 s limit, and the answer is `Unavailable`. The answer says whether the commit was signed (`Committed { signed,
  .. }`); a failed signing answers `SigningFailed { output }` with git's words, and no signed commit exists. A
  signer that keeps git's output open after git exits is stopped at the same 60 s limit, and the answer is
  `Unavailable`. The existing `commit_tree` and `commit_with_hooks` are unchanged and never sign.
- `config_origin(dir, key)` (`VcsReads`): the value git uses for a key, with its scope (system, global, local or
  worktree) and the absolute path of the file that set it; `None` when no file sets it.
- A git that is found but will not start answers `Failed`, its message starting `git could not be started:`, with
  the system's error number in the new `VcsFailure::os_error`. On every system but Windows, `EAGAIN`, `EMFILE` and
  `ENFILE` are tried twice more first (after 100 ms, then 400 ms). A folder git may not enter answers `Failed` too.
  A git whose output cannot be read, or whose reader thread fails, answers `Failed`, its message naming the stream
  and the read error. `Unavailable` now means only that no git was found or that the library's own time limit
  stopped git. Before, all of these answered `Unavailable`.
- No signature changes: three new methods, and a new field on `VcsFailure`, which is `#[non_exhaustive]`.

## 0.7.2 — 2026-12-10

**A folder that does not exist answers `NotAWorkingCopy`.**

What changes:

- A folder that does not exist, or a path that is not a folder, answers `VcsError::NotAWorkingCopy` and starts no
  git, in every question that runs git in it. Before, it answered `Unavailable`, the same as no git on `PATH`.
  `release_tags` still answers `Failed` in a folder outside any repository.
- The README, `AI_START_HERE.md` and `llms.txt` give one path for a newcomer: get it, a first program
  (`examples/first_question.rs`, whose answers the suite checks), what each error means, the test receipt and how to contribute.
- No signature changes.

## 0.7.1 — 2026-12-09

**A URL's password is never shown in a failure's message or in the stop notice.**

What changes:

- A URL's user part is masked in a failure's `message` as well as its `args`, git's own words included: each URL
  from just after `://` to the last `@` before the next `://` or the end, so a password holding an unencoded `/`,
  `?` or `#` is never partly shown. Before, git's own error text could carry such a password, and so could the line
  the library prints to stderr when it stops a stuck git; both are masked now. One limit: a password holding `://`
  is masked only after its last `://`; write it encoded (`%3A%2F%2F`) to keep it whole.
- Question 63's own reads run with the settings the other reads use (`GIT_OPTIONAL_LOCKS=0`,
  `-c diff.autoRefreshIndex=false`).
- No signature changes.

## 0.7.0 — 2026-12-09

**Reads touch nothing and see stored objects; `VcsFailure` says which git failed and how.**

What changes:

- Questions 1 to 30 read what is stored, never what a replace ref or a graft shows, as questions 31 on already did.
  Answers change only in a repository with a `refs/replace/` ref or a graft file: those that read a commit's tree,
  parents or a blob through HEAD or a given revision.
- Every read among questions 1 to 30 touches nothing: `GIT_OPTIONAL_LOCKS=0` and `-c diff.autoRefreshIndex=false`.
- The write floor, git 2.46.0, is tested on a real 2.46.0 build.
- `VcsFailure` gains `args` (git's arguments as run, a URL's user part masked; empty when no git ran) and `signal`
  (the signal that ended git; always `None` on Windows). A git ended by a signal the library did not send answers
  `Failed` as before, now with its signal and no exit status.
- Breaking: `VcsFailure` is `#[non_exhaustive]`. Build one with `VcsFailure::new(message, exit_status)`, not a struct
  literal, and a pattern that names its fields ends with `..`.

## 0.6.13 — 2026-12-09

**A busy machine no longer stops `files_as_tree`.**

What changes:

- `files_as_tree`'s `git add` is never taken as stuck: like `read-tree` and `write-tree`, it often shows no progress for
  several seconds on a busy machine while it writes the index. Only the total limit applies to it. Every git the crate
  runs that writes an index is now bounded this way or runs with no time limit.
- No signature changes.

## 0.6.12 — 2026-12-09

**A new question on `VcsReads`.**

What changes:

- `folder_ignored_folders`: the topmost folders under a folder that its own `.gitignore` files keep out, nested
  checkouts included. It runs no git and needs no `.git`. A kept-out folder is listed and not entered.
- Additive: no signature changes. A type that implements `VcsReads` itself gets the new question as `Unavailable`.

## 0.6.11 — 2026-12-09

**A new question on `VcsReads`.**

What changes:

- `uncommitted_diff_as_stored`: `uncommitted_diff`'s diff, except that `core.fileMode` is not pinned, so the repository's
  own setting decides and a changed exec bit is no change where file modes are off, as `git add` would store it. It
  reads objects as stored. `uncommitted_diff` is unchanged.
- Additive: no signature changes. A type that implements `VcsReads` itself gets the new question as `Unavailable`.

## 0.6.10 — 2026-12-09

**A new question on `VcsReads`.**

What changes:

- `file_kind_settings`: the effective `core.fileMode` and `core.symlinks` for a repository, as `FileKindSettings`,
  with git's defaults when unset. A submodule's or nested repository's folder answers for that repository. One bounded
  `git config` read.
- Additive: no signature changes. A type that implements `VcsReads` itself gets the new question as `Unavailable`.

## 0.6.9 — 2026-12-09

**Reference writes are never taken as stuck.**

What changes:

- `move_refs` and `put_on_branch` run their git with no time limit. A silent, slow `reference-transaction` hook is
  no longer taken as stuck, so git is not killed mid-transaction and no `.lock` is left behind. Only the caller's
  deadline or cancel handle (`GitVcs::under`) stops them, and a stop names any lock left in `locks_left`.
- No signature changed.

## 0.6.8 — 2026-12-09

**A new question on `VcsReads`.**

What changes:

- `head_watch_paths`: the existing files to watch so that any move of HEAD changes one of them, for a repository or a
  linked worktree. It reads files only and runs no git.
- Additive: no signature changes. A type that implements `VcsReads` itself gets the new question as `Unavailable`.

## 0.6.7 — 2026-12-08

**The crate is published to crates.io.**

What changes:

- `cargo add ccvcslib` installs it. The release workflow publishes each `v*` tag to crates.io; a tag with a
  qualifier publishes nothing.
- No code changed.

## 0.6.6 — 2026-12-08

**`sparse_off` fixes.**

What changes:

- `sparse_off` (85): a call stopped while filling a copy with no index now leaves no index behind, so the repeat
  finishes writing every file. In 0.6.5 a repeat could answer `Ok` with files still unwritten.
- Its `rev-parse` and whole-copy check run bounded.
- Internal cleanups; no signature changed.

## 0.6.5 — 2026-12-08

**Git writes are not stopped as stuck; a new question makes a working copy whole.**

What changes:

- A bounded `read-tree`, `update-index`, `checkout-index` or `write-tree` is never stopped as stuck; only its total
  limit applies, so a busy machine no longer fails a squash at 10 s. Reads keep the stuck limit.
- New `VcsWorkingCopies` question `sparse_off` (85): makes a working copy whole, as `git sparse-checkout disable`
  does, keeping local edits, deleted files and untracked files. A copy already whole is unchanged, a copy with no
  index yet is filled whole, and a call after a stopped run finishes it. No time limit; a stopped call names
  `index.lock`.
- `fill_working_copy` (65) now leaves the index stat data fresh, so no tracked file shows as changed to `git status`
  or `git diff-files` without a refresh.
- `folder_ignored_files` (83) skips any entry named `.jj`, file or folder, at any depth, whatever the `.gitignore`
  rules say; that is the one place its answer differs from git's `ls-files -o -i`.
- Additive: no signature changes.

## 0.6.4 — 2026-12-08

**Two new questions on `VcsReads`.**

What changes:

- `folder_ignored_files`: the files under a folder that the folder's own `.gitignore` files keep out, with no `.git`
  needed and no parent repository's rules, `info/exclude` or `core.excludesFile` applied.
- `sparse_leaves_out`: whether a working copy's sparse patterns leave a path out, answered per path from
  `info/sparse-checkout` in cone and no-cone mode alike.
- Neither runs git. Both match by git's ignore-pattern rules (gitignore(5)). A type that implements `VcsReads`
  itself gets the new questions as `Unavailable`.
- Additive: no signature changes.

## 0.6.3 — 2026-12-07

**Four new questions on `VcsReads`.**

What changes:

- `is_sparse`: whether a working copy leaves any tracked path out of its working tree, read from the index file with
  no git run where it can be.
- `tracks_path`: whether the index tracks a path, or anything under it as a folder, in one literal pathspec read.
- `ignore_rule_files_by_role`: the ignore-rule files in reading order as `IgnoreRuleFile`s with their roles
  (`IgnoreRole::WorkingCopyExclude`, `RepositoryExclude`, `ExcludesFile`), naming the common repository's
  `info/exclude` that git applies in a linked worktree. `ignore_rule_files` is unchanged.
- `worktree_link`: what a working copy's own `.git` entry says (`WorktreeLink::Absent`, `Folder`,
  `Linked { admin, common }` or `Unknown`), from files only, so it answers for a half-removed worktree where git
  fails.
- New public types: `IgnoreRuleFile`, `IgnoreRole`, `WorktreeLink`. A type that implements `VcsReads` itself gets the
  new questions as `Unavailable`.
- Additive: no signature changes.

## 0.6.2 — 2026-12-07

**A git call given up on is stopped like a failed wait.**

What changes:

- A git call given up on for being stuck or past its total limit is now stopped like a failed wait: a call with a
  deadline or cancel handle ends git with its whole process group (a hook-started git is stopped alone); other calls
  kill git as before.
- No signature changes.

## 0.6.1 — 2026-12-03

**`set_index` and `commit_with_hooks` leave a partial copy's files alone.**

What changes:

- `set_index`, and the private index of `commit_with_hooks`, no longer run `sparse-checkout reapply`. In a partial
  (cone) copy they mark skip-worktree only the entries outside the cone whose file is absent from disk, and never
  write or remove a file. A file added outside the cone with `add --sparse` stays on disk.
- `set_index` works from any folder of the copy.
- No signature changes.

## 0.6.0 — 2026-12-03

**Atomic push takes an operation label, and `files_as_tree` understands a partial (cone) copy.**

Breaking:

- `push_refs_atomic`, on `Vcs` and on `VcsRemotes`, takes a fourth argument, `label: Option<&OperationLabel>`, as
  `push_refs` does. Pass `None` for the 0.5.0 behaviour; an implementor adds the parameter.

What changes:

- `files_as_tree` in a partial (cone) copy keeps the entries of `base` that lie outside the cone and are absent from
  disk, takes files on disk outside the cone like any other, and never answers `Failed` for a path outside the cone.
  The cone is read from the sparse patterns.
- Internal: several large files are split into one file per method; no behaviour change.

## 0.5.0 — 2026-12-03

**Deadlines and cancellation, and capability traits.**

Breaking, so read these two first:

- `VcsError` has a new variant, `Stopped { stop, locks_left }`. A caller that matches `VcsError` exhaustively needs an
  arm for it.
- `Vcs` is now the union of five capability traits: `VcsReads`, `VcsWrites`, `VcsWorkingCopies`, `VcsRemotes` and
  `VcsHooks`. Every `Vcs` is each of them, and a test double implements only the trait and methods it uses. Where
  you call a method on a concrete `GitVcs`, import `Vcs` or a capability trait, not both: rustc reports E0034.

What arrives:

- Deadlines and cancellation: `GitVcs::under(CallControl)` gives every call, network ones included, a deadline and a
  cancel handle. A stopped call ends git with its whole process group (a job object on Windows) and names every lock
  file it left in your repository; the library removes none.
- New questions: `index_entries` (every index entry with its path, kind, object id and stage; the kind is the mode git
  recorded, never the disk's), `push_refs_atomic` (all-or-none push), `write_blob` (a blob from the exact bytes given),
  `tree_of_entries` (a tree from given entries, with the repository's own index untouched) and `commit_signature`
  (git's verdict on a commit's signature; one git cannot check is `CannotCheck`, never `Unsigned`).
- `commit_with_hooks` commits what the pre-commit hook staged, as git does.
- The limit of `min(CPUs, 8)` git processes per user now holds for every call.
- A read in a partial clone does not fetch from the network on git 2.44 or later.
- `write_paths_from` in a partial clone fetches the missing blobs itself before it writes, which works around a Git
  for Windows lazy-fetch bug.
- Windows: an exclude pathspec no longer breaks git, and names holding `[`, `]`, `*` or `?` are left out literally;
  path, line-ending, `HOME` and lock-name fixes; the CPU time of a process is read on Windows.
- For a push to a URL or path, the library promises nothing about remote-tracking refs, since git versions differ.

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
