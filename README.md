# ccvcslib

The Code Chi VCS library: one Rust library through which every Code Chi tool asks its questions of version control
and makes its low-level changes to it. Git is the only system behind it today.

- The questions are the trait `Vcs`, named for what a tool asks (the files tracked at a revision, a file's bytes at a
  revision, the root of the working copy), not after git commands. `GitVcs` answers each one.
- Public functions take and return plain values: paths, strings, revision ids, lists.
- It works the same on macOS, Linux and Windows.
- It runs git and nothing else. No public function runs an arbitrary git command.

## Using it

Add it from crates.io:

    cargo add ccvcslib

Or pin a tag in your `Cargo.toml`. A tagged version never changes.

    ccvcslib = { git = "https://github.com/codedaptive/ccvcslib", tag = "v0.7.1" }

The writes need git 2.46.0 or later; ask `system_version` once and check `meets_write_floor` before the first write.
The floor is tested on a real git 2.46.0 build (built from the kernel.org tarball, checksum verified; 2026-12-09):
`GIT_ADVICE=0` keeps git's hints off stderr there, and question 62's `read-tree --no-sparse-checkout` works there.
Both checks passed (spec section 24).
At most `min(CPUs, 8)` git processes started by the library run at once for each user (`docs/spec/SPEC-wuji-questions.md`, section 6).

### Capabilities

`Vcs` is the union of five capability traits: `VcsReads`, `VcsWrites`, `VcsWorkingCopies`, `VcsRemotes` and
`VcsHooks`. Every `Vcs` (so `GitVcs`) is each of them. A caller that needs one capability bounds on it
(`fn f(vcs: &impl VcsReads)`). Every capability method defaults to `Unavailable`, so a test double implements only
that trait and only the methods its test calls. Do not import `Vcs` and a capability trait together where you call a
method on a concrete `GitVcs`: rustc cannot tell which trait's method you mean (E0034).

### Deadlines and cancellation

`GitVcs::under(CallControl)` gives a call a deadline, a cancel handle, or both. A stopped call answers
`VcsError::Stopped { stop, locks_left }`: the git it ran is ended with its whole process group (a job object on
Windows), and every lock it leaves in your repository is named in `locks_left`; the library removes none. A caller
that matches `VcsError` exhaustively needs an arm for it. The process cap holds for every call (section 6).

### Changed in 0.7.1

- A URL's user part is masked in a failure's `message` as well as its `args`, git's own words included: each URL
  from just after `://` to the last `@` before the next `://` or the end, so a password holding an unencoded `/`,
  `?` or `#` is never partly shown (spec section 25). Before, git's own error text could carry such a password,
  and so could the line the library prints to stderr when it stops a stuck git; both are masked now. One limit: a
  password holding `://` is masked only after its last `://`; write it encoded (`%3A%2F%2F`) to keep it whole.
- Question 63's own reads run with rule 6's settings (`GIT_OPTIONAL_LOCKS=0`, `-c diff.autoRefreshIndex=false`).
  No signature changes.

### Changed in 0.7.0

- Questions 1 to 30 read what is stored, never what a replace ref or a graft shows (spec section 1, rule 9), as
  questions 31 on already did; question 51 and question 74's hook runs keep plain git's view. Answers change only in
  a repository with a `refs/replace/` ref or a graft file: those that read a commit's tree, parents or a blob through
  HEAD or a given revision (spec section 24).
- Every read among questions 1 to 30 touches nothing: `GIT_OPTIONAL_LOCKS=0` and `-c diff.autoRefreshIndex=false`
  (spec section 1, rule 6).
- `VcsFailure` says which git failed and how (spec section 25). It gains `args` (git's arguments as run, a URL's
  user part masked; empty when no git ran) and `signal` (the signal that ended git; always `None` on Windows). A git
  ended by a signal the library did not send answers `Failed` as before, now with its signal and no exit status.
  Breaking: `VcsFailure` is `#[non_exhaustive]`. Build one with `VcsFailure::new(message, exit_status)`, not a
  struct literal, and a pattern that names its fields ends with `..`.

### Changed in 0.6.13

- Question 57's `git add` (as `files_as_tree` runs it) is never stopped as stuck: like `read-tree` and
  `write-tree`, it often shows no progress for several seconds on a busy machine while it writes the index. Only the
  total limit applies to it. Every git the crate runs that writes an index is now bounded this way or runs with no
  time limit (spec section 1, rule 7; section 23).

### New in 0.6.12

- `folder_ignored_folders(dir)` (question 89, on `VcsReads`): the topmost folders under `dir` that `dir`'s own
  `.gitignore` files keep out, read and matched as `folder_ignored_files` (83) does, with no git and no `.git`
  needed. A kept-out folder is listed and not entered. A sub-folder holding `.git` (a nested checkout) is judged as a
  folder and never entered. `.git` and `.jj` are skipped, and a link is never followed or listed. A folder whose files
  alone are kept out is not listed; question 83 gives those files. Questions 83, `is_ignored` and `ignored_folders`
  are unchanged (spec section 22). Additive; no signature changed.

### New in 0.6.11

- `uncommitted_diff_as_stored(dir)` (question 88, on `VcsReads`): `uncommitted_diff` (21)'s diff, except that
  `core.fileMode` is not pinned, so the value git uses in `dir` decides, and that it reads objects as stored (spec
  section 1, rule 9), where question 21 kept git's view through replace refs and grafts. In a repository with
  `core.fileMode` off, a changed exec bit is no change, as `git add` would store it. Ask it with a submodule's or nested
  repository's own folder for that repository's diff. Question 21 is unchanged (spec section 21). Additive; no
  signature changed.

### New in 0.6.10

- `file_kind_settings(dir)` (question 87, on `VcsReads`): the effective `core.fileMode` and `core.symlinks` for the
  repository at `dir`, as `FileKindSettings { file_mode, symlinks }`, from every config file git reads (global,
  system and includes too), with git's defaults when unset (`file_mode` true; `symlinks` true, false on
  Windows). A submodule's or nested repository's folder answers for that repository; ask `uncommitted_diff` (21) with
  the same folder for its diff. One bounded `git config` read (spec section 20). New public type:
  `FileKindSettings`. Additive; no signature changed.

### Changed in 0.6.9

- `move_refs` (52) and `put_on_branch` (53) run their git with no time limit: a silent, slow
  `reference-transaction` hook is never taken as stuck, so the call no longer kills git mid-transaction and leaves a
  `.lock` behind. Only the caller's deadline or cancel handle stops them (`GitVcs::under`); a stop names any lock left
  in `locks_left` (spec section 19). No signature changed.

### New in 0.6.8

- `head_watch_paths(dir)` (question 86, on `VcsReads`): the files to watch so that any move of HEAD changes one of
  them: HEAD, the loose file of the branch it names (or the nearest folder above it that exists, for an unborn or
  packed-only branch) and packed-refs; HEAD alone when detached; in a linked worktree, its own HEAD and the common
  dir's ref files; in a reftable repository, `reftable/tables.list` (its own, plus the common dir's for a linked
  worktree). It reads files only and runs no git. A changed path does not always mean HEAD moved, and the paths can
  change: read HEAD again and ask again after any change (spec section 18). Additive; no signature changed.

### Changed in 0.6.7

- `.github/workflows/release.yml`: a `v*` tag without a qualifier publishes that version to crates.io
  (`cargo add ccvcslib`); the workflow runs no tests. No code changed.

### Changed in 0.6.6

- `sparse_off` (85): a call stopped while filling a copy with no index now leaves no index behind, so the repeat
  finishes writing every file (in 0.6.5 a repeat could answer `Ok` with files still unwritten). Its `rev-parse` and
  whole-copy check run bounded, as spec section 5 rule 3 says. No signature changed.

### Changed in 0.6.5

- A bounded `read-tree`, `update-index` or `write-tree` is never stopped as stuck; only its total
  limit applies, so a busy machine no longer fails a squash at 10 s. Reads keep the stuck limit (spec section 1,
  rule 7).
- New `VcsWorkingCopies` question `sparse_off` (85): makes a working copy whole, as `git sparse-checkout disable`
  does, keeping local edits, deleted files and untracked files; a copy already whole is unchanged, a copy with no
  index yet is filled whole, and a call after a stopped run finishes it. No time limit. A call stopped while
  turning sparse checkout off names `index.lock`, `config.lock` and `config.worktree.lock`; one stopped while filling
  a copy with no index (through a private index) names none, and the repeat finishes the fill.
- `fill_working_copy` (65) now leaves the index's stat data fresh, so no tracked file shows as changed to
  `git status` or `git diff-files` without a refresh.
- `folder_ignored_files` (83) skips any entry named `.jj`, file or folder, at any depth, whatever the `.gitignore`
  rules say; that is the one place its answer differs from git's `ls-files -o -i`.

### Changed in 0.6.4

- Two new `VcsReads` questions (spec section 16), additive, so no signature changes, and neither runs git:
  `folder_ignored_files` (question 83), the files under a folder that the folder's own `.gitignore` files keep out,
  with no `.git` needed and no parent repository's rules, `info/exclude` or `core.excludesFile` applied;
  `sparse_leaves_out` (84), whether a working copy's sparse patterns leave a path out, answered per path from
  `info/sparse-checkout` in cone and no-cone mode alike. Both match by git's ignore-pattern rules (gitignore(5)).
  A type that implements `VcsReads` itself gets them as `Unavailable`.

### Changed in 0.6.3

- Four new `VcsReads` questions (spec section 15), additive, so no signature changes: `is_sparse` (question 79),
  whether a working copy leaves any tracked path out of its working tree, read from the index file with no git run
  where it can be; `tracks_path` (80), whether the index tracks a path or anything under it as a folder, in one
  literal pathspec read; `ignore_rule_files_by_role` (81), the ignore-rule files in reading order as
  `IgnoreRuleFile`s with their roles (`IgnoreRole::WorkingCopyExclude`, `RepositoryExclude`, `ExcludesFile`;
  `ignore_rule_files` is unchanged), naming the common repository's
  `info/exclude` that git applies in a linked worktree; `worktree_link` (82), what a working copy's own `.git` entry
  says (`WorktreeLink::Absent`, `Folder`, `Linked { admin, common }` or `Unknown`), from files only, so it answers
  for a half-removed worktree where git fails. A type that implements `VcsReads` itself gets them as `Unavailable`. New public types:
  `IgnoreRuleFile`, `IgnoreRole`, `WorktreeLink`.

### Changed in 0.6.2

- A git call given up on for being stuck or for running past its total limit (spec 1.7) is now stopped the way a
  stopped call is: a call with a deadline or cancel handle ends git with its whole process group, so no child git
  started is left running, except that a git started under a hook (it inherits `CCVCSLIB_GIT_SLOT`) has no group of
  its own, so its own stop ends that git alone, never its parent's group; a call with neither kills git itself, as
  before. No signature changes.

### Changed in 0.6.1

- `set_index` (question 61), and the private index of `commit_with_hooks` (question 74), no longer run
  `sparse-checkout reapply`: in a partial copy they mark skip-worktree only the entries outside the cone whose file is
  absent from disk, and never write or remove a file. A file added outside the cone with `add --sparse` stays on disk.
  `set_index` works from any folder of the copy. No signature changes.

### Changed in 0.6.0

- Breaking: `push_refs_atomic` (on `Vcs` and `VcsRemotes`) takes a fourth argument, `label: Option<&OperationLabel>`,
  as `push_refs` does. Pass `None` for the 0.5.0 behaviour; an implementor adds the parameter.
- `files_as_tree` in a partial (cone) copy: an entry of `base` outside the cone that is absent from disk keeps
  `base`'s value, a file on disk outside the cone is taken like any other, and the reply is never `Failed` for a path
  outside the cone (question 57).

### New questions in 0.5.0

- `index_entries(dir)` (question 75): every entry of the index, in index order, with its path, kind, object id and
  stage. The kind is the mode git recorded in the index, never the mode on disk.
- `push_refs_atomic(dir, remote, pushes)` (question 69a): question 69's push, all or none (`git push --atomic`).
  0.6.0 adds 69's optional operation label as a fourth argument (above).
  When any push is refused, the remote keeps what it held. A remote that cannot push atomically is `Failed`, and
  nothing is pushed ref by ref.
- `write_blob(dir, bytes)` (question 76): stores the bytes exactly as given, with no filter or line-ending
  conversion, and answers the blob's id.
- `tree_of_entries(dir, entries)` (question 77): writes the tree holding exactly the given entries and answers its
  id, on a temporary index; the repository's own index is untouched.
- `commit_signature(dir, commit)` (question 78): the verdict git gives a commit's signature under the repository's
  own settings, with the signer and key when git prints them. A signature git cannot check is `CannotCheck`, never
  `Unsigned`.

Also changed: the exclude pathspec is written so Windows git reads it (question 57); a read in a partial clone does
not fetch from the network on git 2.44 or later (older git may still fetch); `commit_with_hooks` commits what the pre-commit hook staged (question 74).

## Building and testing

    cargo test

The tests that run git make a throwaway repository in a temporary folder and remove it. `tensile.toml` declares the
same three groups as checks for `ccjin run`; `tao.toml` is the rule file for `cctao check`.

Each tag is cut after the whole suite and the lint pass on macOS. Windows and Linux are supported by design: no
Unix-only call without its Windows form. The suite is not run there, so tags after v0.6.1 were not run on Windows or
Linux. From v0.5.0 to v0.6.1, each tag also passed the suite on macOS, Windows and Linux on GitHub Actions, in the run at its commit:
v0.6.1 (<https://github.com/codedaptive/ccvcslib/actions/runs/47156439335>),
v0.6.0 (<https://github.com/codedaptive/ccvcslib/actions/runs/47108068721>),
v0.5.0 (<https://github.com/codedaptive/ccvcslib/actions/runs/47070043380>).

The ssh signing tests need `ssh-keygen`; on a system without it they return early.

Some test rows do not run on Windows, each with its reason in the test: file names Windows cannot hold (a `*`, `?`,
`:` or `\`, a name ending in a space, a newline); the check that a process reads as runnable or waiting, since the
Windows reading carries CPU time only; and rows that start `sleep` or `true`, which Windows does not have. Windows has
its own rows instead where its behaviour differs, such as the lock names git
takes there.
