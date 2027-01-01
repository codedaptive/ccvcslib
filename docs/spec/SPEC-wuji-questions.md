# Spec: the questions Code Chi Wuji asks (milestone 1, Wuji step 2)

Owner: Ccvcslib-Designer. Changes to this file are recorded in `docs/adr/`. Build to this text.

Source of the asks: Designer-Mortar's `ccvcslib-questions-from-wuji-2026-11-28.md` (labels R1-R23, W1-W21, section C).
Today each one is done by mortar's `gitio` crate (`~/devlop/mortar/crates/gitio/src/git_<name>.rs`), named on each
question so the builder can read how it is done today and borrow its test cases. gitio is not a reference for what
to build: this spec is. Where this spec is silent, ask Ccvcslib-Designer, who answers in this spec.

The labels R/W are Designer-Mortar's; ccvcslib numbers its questions after the existing 30 (`src/vcs.rs`).

## Status of the batches

| Batch | Content | State |
|---|---|---|
| 1 | Conventions, reads (questions 31-51) | this file |
| 2 | Writes except W4 and W20 (questions 52-70) | this file |
| 3 | The git-process cap, the version floor, W20 (questions 71-73), W4 (74) | this file |
| 4 | W4 made Wuji's way (74, Bob 2026-11-29), W7's excludes taken out while adding (57), R7 and R16 answering every commit and path git stores (39, 46) | this file |
| 5 | W11 losing no work in a partial copy (62), W9 and W12 taking every path git stores (59, 63), W10 setting the index under local edits (61) | this file |
| 6 | Milestone 4 (Bob 2026-12-02, v0.5.0): q57's excludes without `\` (Windows), no lazy fetch on reads and no time limit on 14 (Jin), index entries (75, Jin), q74 commits what pre-commit stages, the cap always held (6), deadlines and cancellation (11), capability traits (12), the systems it runs on (13), atomic push, blobs and trees from bytes, signatures (14) | this file |
| 7 | v0.6.3 (Bob 2026-12-07, for Tessera's Done 9): a sparse copy without a git run (79), whether the index tracks a path (80), ignore-rule files with their roles (81), a working copy's `.git` link read from files (82) (15) | this file |
| 8 | v0.6.4 (Bob 2026-12-08, creator #986, for Jin's ccjin): the files a folder's own `.gitignore` files keep out (83), whether the sparse patterns leave a path out (84), no git run in either (16) | this file |
| 9 | v0.6.5 (Bob 2026-12-08, creator #1032, for Mortar and Jin): index and file writers never taken as stuck (rule 7), a copy made whole (85), q65 leaves the index's stat data fresh, q83 skips `.jj` (17) | this file |
| 10 | v0.6.8 (Bob 2026-12-08, creator #1192, for Tessera's watcher): the paths whose change means HEAD moved (86), no git run (18) | this file |
| 11 | v0.6.9 (Bob 2026-12-09, creator #1262, for Orc-Wuji's 0.9.3): ref writes (52, 53) with no time limit (rule 7) (19) | this file |
| 12 | v0.6.10 (Bob 2026-12-09, creator #1289, for Jin): the `core.fileMode` and `core.symlinks` git uses in a folder (87); question 21 unchanged (20) | this file |
| 13 | v0.6.11 (Bob 2026-12-09, creator #1321, for Jin): question 21's diff with the repository's own `core.fileMode` (88) (21) | this file |
| 14 | v0.6.12 (Bob 2026-12-09, creator #1360, for Jin): the topmost folders a folder's own `.gitignore` files keep out, nested repositories included (89), no git run (22) | this file |
| 15 | v0.6.13 (Bob 2026-12-09, creator #1433, for Orc-Wuji): every git that writes an index is never taken as stuck (rule 7) (23) | this file |
| 16 | v0.7.0 (Bob 2026-12-09, creator #1470): rules 6 and 9 cover questions 1 to 30; the git 2.46.0 floor checked by a run (24); a failure names git's args and the signal that ended it (25, creator #1478) | this file |
| 17 | v0.7.2 (Bob 2026-12-10, creator #1648, milestone 17): a `dir` that does not exist answers `NotAWorkingCopy`, not `Unavailable` (26) | this file |
| 18 | v0.7.3 (Bob 2026-12-11, creator #13922, for Wuji 0.9.5): commits signed as git's configuration says (90, 91) (27); a configuration key's value with its scope and file (92) (28); a git that cannot be started answers `Failed` with the cause, after two more tries (29, creator #1874) | this file |
| 19 | v1.0.1 (creator #2092, required, for Orc-Wuji and Orc-Dan): output read from git counts as work, and question 56's `replay` is never taken as stuck (rule 7) (30) | this file |
| 20 | v1.0.2 (creator #2112, for Orc-Ting): question 57's `add` has no time limit (rule 7) (31) | this file |
| 21 | v1.0.3 (creator #2216, required, for Dan, Ting and moot): question 56's `replay` has no time limit (rule 7) (32) | this file |
| 22 | v1.0.4 (creator #2255, for Orc-Jin): question 32's `for-each-ref` is never taken as stuck (rule 7) (33) | this file |
| 23 | v1.0.5 (creator #2298, for Orc-Jin): question 32's `for-each-ref` has no time limit (rule 7) (34) | this file |
| 24 | v1.0.6 (creator #2323, for Orc-Wuji): question 62 refuses an untracked file at a path the move removes (35) | this file |
| 25 | v1.1.0 (creator #2372, for Orc-Wuji): questions 69b and 69c, pushes that also answer the remote's messages (36) | this file |
| 26 | v1.1.0 (creator #2394, for Wuji): under the hook policy, git keeps the caller's identity (37) | this file |
| 27 | M20 (Bob 2026-12-17, creator #2404): the workspace of seven layer crates and their layer table (38) | this file |
| 28 | M20 W2 (Orc #2701, lib #2700): a question's own file reads go through `GitFiles` in `ccvcslib-run-api` (38, rule 4a) | this file |
| 29 | M20 W2-W3 (Coord-lib #2740, #2747, #2756, #2769, #2772): `GitRun`'s ten methods and the fields each honours, `GitFiles`' reads and writes, hidden accessors (38, rules 4, 4a, 6) | this file |
| 30 | Bob 2026-12-20 (creator #2816, Orc #2817, for Ting): a folder's lineage, its layers from the origin down (93, 93a) (39) | this file |
| 31 | Designer-Ting's amendments (#2828, Orc #2829): changes against the layer above, a parent and a trunk the repo names, the lineage's watch paths (93b), blob ids (39) | this file |
| 32 | Orc-Wuji #2837 (Orc #2838): setting and removing a branch's recorded parent and the trunk (94, 95) (39) | this file |
| 33 | Designer-Ting #2848 (Orc #2849): question 13's entries carry their size (40) | this file |
| 34 | M20 W4 (Coord-lib #2921, #2936, #2991, lib #3011, #3040; Orc #2847, #2888, #2895): which tests stay on real git (38, rule 5) and the test lists trimmed to it (17, 18, 26, 37); cases named checked on git (1 rule 6, 8, 49, 69); lineage on an unborn `HEAD` and a non-UTF-8 path (39); question 57's `Failed` moves nothing | this file |
| 35 | creator #3401 (Ccvcslib-Orc #3402, for Wuji #16036): question 57 keeps `base`'s value for every entry outside the cone, on disk or not (41) | this file |
| 36 | 1.3.0 (Bob 2026-12-22, creator #3569, for Ting): question 13's entries carry their path as stored, so a name that is not UTF-8 no longer fails the listing; the first bytes of stored objects (96) (42) | this file |
| 37 | 1.3.1 (Tao, creator #3754, Ccvcslib-Orc #3755): questions 12 and 17 take a path starting with `-` as it is (1, rule 4) | this file |
| 38 | 1.4.0 (Ting, creator #3820, Ccvcslib-Orc #3821): the whole sparse set in file order, with the cone setting (97) (43) | this file |
| 39 | 1.5.0 (Bob through creator #3946/#3947, for Ting 1.2; Ccvcslib-Orc #3950): the paths to watch for a change to the sparse set (98), no git run (44) | this file |
| 40 | Bob 2026-12-23 (creator #4274, Director-Ccvcslib #4275): Intel Macs (`x86_64-apple-darwin`) are not supported (13) | this file |
| 41 | Bob 2026-12-24 (creator #4482, Ccvcslib-Orc #4495, for Wuji's `add-release`): release lines made from questions 1, 31-33, 43, 49, 52, 68, 69a and 72, with what Wuji relies on from them; no new question (45) | this file |
| 42 | Neon defensive review (creator #4514; Ccvcslib-Orc #4520, Coord-lib #4542): only a runnable file counts as the git found on `PATH`, and an empty `PATHEXT` is taken as `.EXE` (46) | this file |
| 43 | Neon defensive review (creator #4514; Ccvcslib-Orc #4521): `Lifecycle` also removes `GIT_SHALLOW_FILE`, `GIT_SUPER_PREFIX`, `GIT_GRAFT_FILE` and `GIT_REPLACE_REF_BASE` (37) | this file |
| 44 | Ting's RevisionFileSource (creator #5765, Ccvcslib-Orc #5766; 1.6.0): question 99, a stored file's size by revision and path without reading it; Ting reads bytes through question 17 below its own size limit (47) | this file |
| 45 | Ting sev 1 (creator #5918 and #5922, Ccvcslib-Orc #5920 and #5924; 1.7.0, internal): questions 4, 5 and 6's listings answer paths as stored, `PathBuf`, never a replaced name (48) | this file |
| 46 | Bob 2026-12-29 (CCV-OVERRIDE-RULE option A, creator #6168; 1.8.0, internal): a rule that blocks has a setting (1, rule 10); the first, the stuck and total git limits on `CallControl` (50) | this file |
| 47 | Ting #47067 (creator #6516): the branch of this working copy without a tracked-file refresh (35a) | this file |

## 1. Conventions every new question keeps

1. **Where it lives.** Each question is a method on `Vcs` with a default body answering `Err(VcsError::Unavailable)`
   (as questions 10-30 do), and `GitVcs` answers it in its own `git_<name>.rs` file, one public symbol per file,
   unit tests in a `_tests.rs` sibling, integration tests under `tests/vcs/` against real git.
2. **Plain values only** (charter, always true 2). Ids are `Revision` (a full object id, sha1 or sha256 length).
   Refs are `String` full names (`refs/heads/x`). Paths are `PathBuf` or `String` as the existing questions use.
   New answer types are plain structs or enums of those, one per file.
3. **Full ids and full ref names.** A revision argument that must be an id is checked to be a full id, 40 or 64
   hex digits, before git runs; failing that is `Failed("not a revision id")`. (Questions 1-30 keep
   `is_revision_id`, which accepts shorter ids; this rule is for questions 31 and later.) A ref argument must start with `refs/`; it is never looked
   up as a short name; failing that is `Failed("not a full ref name")` before git runs.
4. **Nothing caller-given reaches git as an option or a pattern.** Any name or path starting with `-` is refused
   before git runs, except the paths of questions 12, 17, 46, 59, 63, 77 (77's go on stdin), 80 and 99 (99's goes on stdin) and the excludes of question 57, which are taken as
   they are (below). Git runs get `--end-of-options` where the subcommand takes it, `--` before paths, and
   `GIT_LITERAL_PATHSPECS=1`. These runs go without that variable: question 57's add, whose excludes need pathspec
   magic, which the variable turns off, so each exclude carries its own magic and stays literal (question 57); and
   question 74's hook runs, which pass git no caller path, and whose hooks' pathspecs are their own (section 9).
   Question 75's `ls-files` (and question 15's, and question 79's fallback read) also runs without it: its one pathspec is the library's own `:/`, the
   top of the working copy, which is magic, and it passes git no caller path.
   Questions 46, 59 and 63 take a path starting with `-` as it is: their paths go after `--` with
   `GIT_LITERAL_PATHSPECS=1` (and question 59's also on stdin to `update-index --index-info`), where git reads each as
   a path whatever its first character, and a file named `-x` is one git stores. Question 57
   takes an exclude starting with `-` as it is: each exclude goes after `--` inside a `:(exclude,glob)` pathspec, so
   the argument git reads starts with `:`. Questions 12 and 17 take a path starting with `-` as it is, and git runs
   for it as for any other path: the path reaches git only inside `<revision>:./<path>`, one argument that starts
   with the revision's hex digits, so git reads it as an object name whatever the path's first character. Their
   answers for such a path are the answers for every path: its text or bytes, None when the revision has nothing
   there, and git's own error as `Failed` (rule 5). Checked on git 2.54: `show <rev>:./-x` printed the file `-x`,
   `show <rev>:./-y` run in `a` printed `a/-y`, `show <rev>:./-d` printed the listing of the folder `-d`, and
   `show <rev>:./-nope` exited 128 with `fatal: path '-nope' does not exist in '<rev>'`.
5. **An expected outcome is an answer, not an error.** "None", "false", "absent" are `Ok`. `Failed` is for git
   breaking or an answer that cannot be used. Git's own errors (exit 128 for an unknown commit) are `Failed` with the
   exit code, never folded into `Ok(None)` or `Ok(false)` unless this spec says so.
6. **Reads touch nothing.** Every read runs with `GIT_OPTIONAL_LOCKS=0` and `-c diff.autoRefreshIndex=false`, and
   writes no index and no ref. Both settings are needed: git rewrites the index for a diff against the working copy
   even with optional locks off, unless `diff.autoRefreshIndex` is false. This holds for every read of every
   question, questions 1 to 30 included (v0.7.0, Bob 2026-12-09), and for a write's own reads. Two exceptions run
   without `-c diff.autoRefreshIndex=false`. Question 2's diffs on its own private copy of the index
   (src/git_changes.rs) run so, so git refreshes that copy as it diffs and a file touched with no change is not
   listed. And (v0.7.3) question 92's two reads (section 28: its `git config` and the `rev-parse --show-toplevel`
   after it) run so: neither reads an index, so the setting protects nothing there, and with it a question for that
   key would answer the crate's own setting. `GIT_OPTIONAL_LOCKS=0` holds for both. The caller's index is never
   written, which is what this rule protects. Checked on git: question 2 in a sparse index whose folder entries
   lie outside the cone reports the change inside it and leaves the index's bytes as they were.
   Every read, questions 1 to 30's reads included (all but 19, 22, 23, 24, 25, 29 and 30), also runs with
   `GIT_NO_LAZY_FETCH=1`, so in a partial clone it never fetches an object from the promisor remote: an object the
   clone lacks is answered as one with no object (git's error is `Failed`; for question 14, an id with no object). The
   exception is question 49's `remote_refs`, which asks the network by design. Writes do not set it: a write that
   checks files out may need the blobs a partial clone fetches. Checked on git 2.56, in a `blob:none` clone:
   `cat-file --batch` printed `<id> missing` for an absent blob and fetched nothing; without the variable it fetched it.
   A write's own reads inside it do not set it either, except question 63's two reads that find missing blobs
   (section 5, question 63) and question 85's whole-copy check (question 79's `ls-files`, which reads no object); `GitVcs::release_tags` may set it or not (its `ls-remote`
   fetches no object either way), and so may the usage probe (`replay -h`) that `can_replay` shares with question
   56's write, which reads no object. Git before 2.44 ignores the variable, so there a read in a partial clone may still
   fetch: reads keep no version floor, and none is added for this, since refusing a read on older git would stop
   every caller that never uses a partial clone.
7. **Limits.** Every read is a bounded run (`git_run`, 10 s stuck, 60 s in all) unless its entry here says otherwise.
   Those two times are defaults: a caller sets either through `CallControl` (section 50).
   A git is working when a thread of its process is running or ready to run (on Linux every task's state is read),
   when its cpu time (user plus kernel) grew since the last look, or when the crate read output from it, on stdout
   or stderr, since the last look (v1.0.1, section 30); stuck means none of the three. On Windows no thread state is
   read: only the cpu time (`GetProcessTimes`) and the output. Where neither thread state nor cpu time can be read,
   git is never taken as stuck; only the total limit applies.
   Nor is a bounded run of an index writer ever taken as stuck (`GitLimit::BoundedWrite`): any git the crate runs
   that writes an index, wherever it runs (a private index included, as questions 57, 59 and 74 use), runs either so
   or with no time limit, never plain bounded. By name: `read-tree`, `update-index`, `write-tree`, and (v0.6.13)
   `add`, `commit`, `checkout-index`, `restore`, `checkout` and `sparse-checkout set` and `add`. A git the crate comes
   to run that writes an index follows this rule without a new entry. A write of a working copy that runs with no
   time limit today (section 5, rule 3) keeps it; this rule never adds a limit. An index writer's work is disk
   work, and a git waiting on a busy disk shows neither a running thread nor cpu growth (Mortar #26873: a plain
   `read-tree --end-of-options <tree>` stopped at 10 s under load; Orc-Wuji, v0.6.13: question 57's `add` quiet
   for 8 to 12 s under load, mostly in system time). Only the total limit applies to them, except question 57's
   `add`, which has no time limit at all (`GitLimit::Unlimited`, v1.0.2, section 31): over a large sparse folder it ran
   past the total limit (Orc-Ting #32355), and it writes only the question's private index. The signing
   `commit-tree` of questions 90 and 91 (v0.7.3, section 27) is never taken as stuck either, for a reason of its
   own: its signer may wait on an agent, a pinentry or a key's touch, which shows neither a running thread nor cpu
   growth. Only the total limit applies to it too. Question 56's `replay` has no time limit at all
   (`GitLimit::Unlimited`, v1.0.3, section 32): it writes only the replayed commits' objects and moves no ref, so a
   stop leaves nothing half-done, and under load a healthy replay was quiet past the stuck limit (v1.0.1, section 30)
   and then ran past the total limit (v1.0.3). `cherry-pick` and `rebase`, which the crate does not run, write an
   index, so they would follow this rule without a new entry. Reads keep the stuck limit; a read found to stall the
   same way is added to this list by name. Question 32's `for-each-ref`, the first so added (v1.0.4, section 33),
   has no time limit at all since v1.0.5 (`GitLimit::Unlimited`, section 34): over about 20,000 loose refs under
   load it was still working at the total limit (Orc-Jin #32901). It writes nothing, so a stop leaves nothing behind.
   A git that writes refs (question 52's `update-ref`, question 53's `symbolic-ref`) has no time limit at all
   (`GitLimit::Unlimited`, v0.6.9): it runs the repository's `reference-transaction` hook, which may be silent and
   slow (Orc-Wuji, creator #1262: a no-op hook took 49 s under load), and a git stopped mid-transaction leaves the
   ref's `.lock` and half a publish behind. Only a caller's deadline or cancel handle (section 11) stops it.
   A git given up on at either limit is stopped as a failed wait is (section 6, item 1), before its slot is freed:
   for a call with a deadline or a cancel handle, with its group, as section 11 stops it; for a call with neither,
   git itself, killed, except the signing run of questions 90 and 91, which is stopped with its own group, its
   signer included, for a call with neither too (section 27). Question 14, `stored_contents`, runs with no time limit (`GitLimit::Unlimited`): how many
   bytes it reads is the caller's (Jin reads a commit's covered blobs, some 324 MB, in one run).
8. **Where it runs.** Every question takes `dir: &Path` first and runs git in it. A `dir` that does not exist, or is
   not a folder, answers `NotAWorkingCopy` and starts no git (section 26). Repository-wide questions answer
   for the repository `dir` is in, from any of its working copies. The exception is questions 48 and 60, which read
   no configuration: they run `git interpret-trailers` in an empty temporary folder, removed on every return, with
   `GIT_CEILING_DIRECTORIES` set to that folder's parent (so no repository is found), `GIT_CONFIG_NOSYSTEM=1` and
   `GIT_CONFIG_GLOBAL=/dev/null`; `dir` is not used for the run.
9. **What is stored, not what is replaced.** Every question, questions 1 to 30 included (v0.7.0, Bob 2026-12-09;
   before it only 1, 2 and 14 of them), runs git with
   `GIT_NO_REPLACE_OBJECTS=1` and `GIT_GRAFT_FILE=/dev/null`, so the ids, trees, parents and contents they read or
   write are the stored ones, never a replace ref's or a graft's; and with `GIT_ADVICE=0`, so git's graft-file hint
   never reaches stderr, where a reply reading git's words would take it for part of them. The exceptions are question
   51, which counts what plain git would print for the user, in git's English text (section 3, question 51), and
   question 74's two hook runs, which give the repository's hooks the repository as plain git shows it (section 9).
   An answer from questions 1 to 30 changes only in a repository holding a replace ref or a graft (section 24).
10. **A rule that blocks has a setting** (Bob 2026-12-24, creator #4507; written on Bob's yes to CCV-OVERRIDE-RULE
    option A, creator #6168, 2026-12-29). A rule the library itself imposes that refuses or stops something git would
    do has a setting that overrides it. Its default is the rule as this spec states it, so a caller that sets nothing
    sees no change. The setting is a plain value the caller passes, on `GitVcs` or on `CallControl` (section 11),
    never an environment variable the library reads. The rule's entry here names the default, the setting, its scope
    (one call, or every call through that `GitVcs`) and its effect. Its refusal or stop names the setting in its
    text. Its tests cover the default and the override.

    Outside this rule:
    - git's own refusals;
    - a request a question cannot answer as asked (rule 3; a path, entry, key or name that is not usable);
    - the security boundaries: rule 4's leading `-`, section 8's label names, and git found only on absolute `PATH`
      entries. These change only on Bob's word.

    A rule without its setting today changes only in the order Bob gives, each as its own change with an ADR. Done:
    the stuck and total limits of rule 7 (section 50). Not yet, in no order until Bob gives one: question 12's 64 MiB
    refusal, no lazy fetch on reads (rule 6), question 62's check for untracked files in the way, and no credentials
    prompt (`GIT_TERMINAL_PROMPT=0`).

## 2. Reads already answered (no new question)

| Ask | Answered by | Note |
|---|---|---|
| R1 commit a revision expression names, peeled | 1, `resolve_revision` | Already peels with `^{commit}` and answers None for a name starting with `-`. |
| R13 paths differing between two revisions, renames off | 2, `changed_between` | Already `--no-renames`; a rename is a deletion and an addition. |
| R16 blob bytes | 14, `stored_contents` | |

`ignore_rule_files` expands a leading `~` in `core.excludesFile` from `HOME`; on Windows, when `HOME` is unset, from
`USERPROFILE`, as Git for Windows does, so it names the files git reads. With neither, `~` is kept as written.

`make_working_copy_at` checks out with `core.autocrlf=false`, as `copy_repository_at` does, so a new copy holds the
committed bytes on every system; the repository's own attributes (`eol`, `text`) still apply.

## 3. Reads to build

Each line: number, method, signature, answer.

### Refs

- **31. `ref_value(dir, name: &str) -> Option<Revision>`** (R2). The id the full ref `name` points at (a symbolic ref
  answers its target's id), None when absent. A corrupt ref reads as None (git cannot tell it from absent). gitio
  `git_read_ref.rs`.
- **32. `refs_under(dir, prefix: &str) -> Vec<RefValue>`** (R3). Every ref whose full name starts with `prefix`
  (every ref when empty), in git's order, an annotated tag left unpeeled. `RefValue { name: String, id: Revision }`.
  A non-empty prefix must start with `refs/`. gitio `git_list_refs.rs`.
- **33. `is_valid_ref_name(dir, name: &str) -> bool`** (R4). Whether `name` is a well-formed full ref name by git's
  rules. A malformed name is `Ok(false)`, not an error. Section 1.3 does not apply: a name outside `refs/`, empty,
  starting with `-`, or holding a NUL is `Ok(false)` with no git run. gitio `git_check_ref_format.rs`.

### Working copies

- **34. `own_store(dir) -> PathBuf`** (R5). The absolute path of `dir`'s working copy's own store folder: the main
  working copy's `.git`, a linked one's `.git/worktrees/<name>`. The shared store stays question 7. gitio
  `git_git_dir.rs`.
- **35. `checked_out(dir) -> CheckedOut`** (R6). `CheckedOut { branch: Option<String>, revision: Option<Revision> }`:
  the full ref HEAD names (None when detached) and its commit (None when unborn). Read in one git run, so the two
  stood together (gitio's two runs could disagree; this does not reproduce that). A HEAD naming a ref outside
  `refs/heads/`, which the one run cannot show, is `Failed("HEAD names no branch git status can show")`. gitio `git_head.rs`.
- **35a. `checked_out_branch(dir) -> Option<String>`** (`VcsReads`). Read only the branch of the working copy
  containing `dir`, including a linked copy or a subfolder. Return `Some` with the full `refs/heads/…` name even
  before the first commit, and `None` only for detached HEAD. Validate the working copy before reading
  `git symbolic-ref -q HEAD`. A bare repository or a HEAD outside `refs/heads/` is `Failed`; preserve other errors.
  Do not run status, scan or refresh tracked files, or fall back to question 35. Use question 35 for a branch and
  revision observed together, and question 36 for working-copy changes.
  Only the quiet detached exit (1) of `symbolic-ref` means `None`. An empty, malformed or non-UTF-8 answer on
  success is `Failed`. A non-branch ref gives question 35's `Failed("HEAD names no branch git status can show")`.
  Section 26 applies to a missing folder, a folder outside a repository and a broken gitfile.
- **36. `working_copy_changes(dir) -> WorkingCopyChanges`** (R14). Three lists of paths relative to the working
  copy's top, each in git's order: `changed` (index or files differ from HEAD; a rename as its old and new path),
  `untracked` (each file named, not folders, except an untracked nested repository, which is one folder entry as git
  lists it), `conflicted` (a conflicted path is in this list only, not in `changed`). Ignored files left out; a clean copy gives three empty
  lists. gitio `git_status_paths.rs`.
- **37. `partial_paths(dir) -> Vec<PathBuf>`** (R15). The cone folders a partial (sparse) working copy holds, in
  git's sorted order; an empty cone is an empty list. A copy that is not partial is `Failed`; one whose patterns are
  not cone mode is `Failed("not cone mode")`. gitio `git_sparse_list.rs`.
- **38. `sibling_working_copies` gains the branch** (R20). `SiblingWorkingCopy` adds `branch: Option<String>` (the
  full ref, None when detached or bare). Question 7's method and order stay; this is a field added to its answer.

### Commits and history

- **39. `commit_details(dir, commit: &Revision) -> CommitDetails`** (R7). `CommitDetails { tree: Revision, parents:
  Vec<Revision>, author: Person, committer: Person, message: String }`, parents in order. Every commit git itself
  reads is answered, except the `git fsck` errors named `Failed` below:
  - `Person { name, email, date }` is each line as git's own reader splits it, what `git log --date=raw` prints for
    `%an`, `%ae`, `%ad` (and `%cn`, `%ce`, `%cd`), never rewritten by `.mailmap`. For a line in the form git writes
    (`<name> <<email>> <seconds> <+|-hhmm>`), these are its bytes as stored, so passing them back to the commit write
    (54) rebuilds the same id. Git's reader normalises other forms (`-0000`, a short offset, zero-padded seconds,
    extra spaces before `<`), and those do not round-trip. A line git reads leniently is answered as git reads it,
    never refused: no date is an empty date; a missing space before `<` or after `>` is read past; text after the zone
    is left out of the date; a line with no `<` is three empty fields. Such a commit cannot be rebuilt by 54 anyway.
  - `message` is every byte after the headers' blank line, exactly (leading blank lines and trailing spaces kept).
    A commit whose headers run to the end of the object, ending in a newline with no blank line after them, has an
    empty message, whatever its `encoding` header. (Git 2.56's `git log` prints the empty message for such a commit
    with no `encoding` header, but prints its `encoding` line, less the first byte, as the body when it has one.)
  - A commit whose `encoding` header names an encoding other than UTF-8 has its message and person lines re-encoded
    to UTF-8 from it, as `git log --encoding=UTF-8` gives them. Where git cannot convert (an encoding name it does
    not know), the bytes stay as stored. Which encodings convert is what the machine's git converts (its iconv), so
    the answer can differ between platforms for the same commit.
  - `Failed`, each a `git fsck` error that git's own writes never make:
    - a commit with no `author` line or no `committer` line (`missingAuthor`, `missingCommitter`);
    - headers that do not end in a newline (`unterminatedHeader`);
    - a message holding a NUL under an `encoding` header other than UTF-8, whether git knows the encoding or not
      (`nulInCommit`; `git log` stops at the NUL, so git gives no whole message to answer).
  - A name, email, date or message that is still not UTF-8 is `Failed`; Wuji refuses those too.
  - An id that names no commit (a tag, a tree) is `Failed`, never peeled.

  Checked on git 2.56 with commits written by `hash-object -t commit --literally`. gitio `git_commit_info.rs`,
  `commit_info_request.rs`, `person.rs`; the cases to test are Designer-Mortar's (`W4-ccvcslib-change-2026-11-29.md`,
  "The third change"), with the lenient lines above.
- **40. `commits_between(dir, base: &Revision, tip: &Revision) -> Vec<Revision>`** (R8). The commits `tip` reaches and
  `base` does not, every parent before its children (topological, oldest first). Empty when `base` is or holds
  `tip`. gitio `git_rev_list.rs`.
- **41. `first_parent_line(dir, base: &Revision, tip: &Revision) -> Vec<Revision>`** (R8). The commits on `tip`'s
  first-parent line that `base` cannot reach, oldest first. Empty when `base` is or holds `tip`. A `base` that is
  not an ancestor is still an answer. gitio `git_first_parent_list.rs`.
- **42. `merge_base(dir, a: &Revision, b: &Revision) -> Option<Revision>`** (R9). The best common ancestor of two
  given ids, None when their histories share none. Question 9's `common_ancestor` stays as it is. gitio
  `git_merge_base.rs`.
- **43. `is_ancestor(dir, a: &Revision, b: &Revision) -> bool`** (R10). True when `a` is reachable from `b`,
  `a == b` included. An unknown commit is `Failed`, never false. gitio `git_is_ancestor.rs`.
- **44. `change_identity(dir, commit: &Revision) -> Option<String>`** (R11). The stable patch id of `commit`'s change
  against its first parent (a root against the empty tree). The same change on any base gives the same id; message,
  author and dates never change it. None when the change is empty. Two runs: the patch text, then
  `patch-id --stable` over it as stdin (`--stable` also overrides `patchid.*` config). The patch text is
  `diff-tree -p --root --diff-merges=first-parent` of `commit` with every setting that shapes the text fixed:
  - flags: `--no-color --no-ext-diff --no-textconv --no-renames --no-relative --src-prefix=a/ --dst-prefix=b/
    --diff-algorithm=myers --indent-heuristic --unified=3 --ignore-submodules=none --submodule=short --full-index`;
  - config for the run, by `-c`: `core.quotePath=true`, `core.attributesFile=/dev/null`,
    `diff.suppressBlankEmpty=false`, `core.bigFileThreshold=512m`, `advice.graftFileDeprecated=false`;
  - environment: `GIT_DIFF_OPTS` empty, `GIT_CONFIG_COUNT=0`, `GIT_NO_REPLACE_OBJECTS=1`, `GIT_GRAFT_FILE=/dev/null`,
    `GIT_ATTR_NOSYSTEM=1`, `GIT_ATTR_SOURCE=<commit>` (attributes from the commit's tree, not the working copy).
  Not fixed, and accepted: the repository's own `info/attributes`, and a shallow boundary (a boundary commit reads as
  a root). Needs git 2.40 (section 7). gitio `git_patch_id.rs` and its tests list the hostile cases to test.
- **45. `series_comparison(dir, old: SeriesRange, new: SeriesRange) -> String`** (R12). Git's range-diff of two
  series as text for a reviewer, non-UTF-8 bytes as U+FFFD. Run with `--no-color`, and with question 44's config
  (`-c`) and its environment less `GIT_ATTR_SOURCE` (there is no one commit to read attributes from); git passes
  both on to the log it runs inside, so the user's injected config, replace refs, grafts and system and user
  attributes do not shape the text. Not fixed, and accepted: the repository's own attributes and the diff settings
  the user configured beyond those, since the text is read by a person and never compared as an id. `SeriesRange { base: Revision, tip:
  Revision }`; one shared base is the same base in both. gitio `git_range_diff.rs`, `git_range_diff_ranges.rs`.

### Trees

- **46. `tree_entry(dir, tree: &Revision, path: &Path) -> Option<TreeEntry>`** (R16). The entry at `path` from the
  root of `tree` (a tree or commit id): None when absent. `TreeEntry { id: Revision, kind: RevisionEntryKind }`
  using the existing kinds (file, link, nested repository) plus folder. A link is not followed. Any path a tree can
  hold can be asked: `path` is bytes on macOS and Linux, so a name that is not UTF-8 is asked as stored (elsewhere a
  path that is not Unicode is `Failed` before git runs), and a path starting with `-` is asked as it is (section 1,
  rule 4). An empty path, one ending in `/` or one holding a NUL is still `Failed` before git runs, and so is one
  with a `.` or `..` segment (`Failed("not a usable tree path")`): no tree entry can hold one (section 47). The cases to
  test are Designer-Mortar's (`W4-ccvcslib-change-2026-11-29.md`, "The third change"). gitio
  `git_tree_entry_typed.rs`, `git_path_kind.rs`.

### Hooks, messages, remotes, disk

- **47. `hooks_folder(dir) -> HooksFolder`** (R17). `HooksFolder { folder: PathBuf, configured: Option<String> }`:
  the absolute folder git runs this repository's hooks from (the shared store's `hooks` unless `core.hooksPath`
  sets one; a relative value resolved against the working copy's top, bare: its store), and the `core.hooksPath`
  value as written, for a caller that refuses a relative one. The refusal stays the caller's. gitio
  `git_hooks_path.rs`; mortar `crates/land/src/guard/check_hooks_path.rs`.
- **48. `message_trailers(dir, message: &str) -> Vec<(String, String)>`** (R18). The trailers of `message` in order,
  folded values unfolded, by git's rules, except that a `---` line does not end the message. Runs no repository
  read and reads no configuration at all (system, user or repository), so no one's trailer settings change the
  answer. gitio `git_trailers.rs`.
- **49. `remote_refs(dir, remote: &str, patterns: &[String]) -> Vec<RefValue>`** and **`remote_push_urls(dir,
  remote: &str) -> Vec<String>`** (R19). The remote's refs matching the patterns (all for none), as git lists them, `HEAD` included when git lists it; the
  peeled `^{}` lines of annotated tags are dropped, since they name no ref (tags stay unpeeled, as in 32); the push URLs as git
  resolves them, in git's order: its `pushurl` entries when set, else its `url` entries (checked on git); a remote
  with no url answers its own name, so a non-empty list is never "no URLs". An unknown remote
  is `Failed`: `remote_push_urls` with git's exit code 2, `remote_refs` with git's exit code 128. A remote name that is empty, starts with `-` or holds a NUL is refused before git
  runs. `remote_refs` makes a network call and runs with no time limit (`GitLimit::Unlimited`, as questions 19 and 25),
  with `GIT_TERMINAL_PROMPT=0` so it cannot wait on a prompt; `remote_push_urls` is bounded. gitio
  `git_ls_remote.rs`, `git_remote_push_urls.rs`.
- **50. `bytes_only_reached_by(dir, refs: &[String]) -> u64`** (R21). The disk bytes of the objects only `refs`
  reach, an upper bound exactly as gitio documents it; an empty list is 0 without running git; an unknown ref is
  `Failed` naming it. gitio `git_disk_usage_only.rs`.
- **51. `listing_size(dir, listing: Listing) -> u64`** (R22). How many characters a listing would print, counted as
  read and never held whole. A character is each byte that is not a UTF-8 continuation byte. `Listing` is one of:
  - `LogWithPatches { base: Revision, tip: Revision, paths }`: `log -p base..tip`, the commits `tip` reaches and
    `base` does not, each with its patch (a caller holding a branch name gets its id from question 31 first);
  - `Diff { from: Revision, to: Revision, paths }`: the patch between two revisions;
  - `DiffToWorkingCopy { paths }`: the patch from the checked-out revision to the working copy's files, staged and
    unstaged together (`diff HEAD`);
  - `Status`: the working copy's status in the long form a person reads (`status --long`).
  Every listing runs with no pager, colour off and no external diff driver; the rest of the user's configuration
  shapes it as it does plain git, since the count stands for what plain git would print. Git's own words in it are
  untranslated, since every run sets `LC_ALL=C`: the count is of git's English text and may differ from what a git
  set to another language prints. Leaves the index
  byte-identical. gitio `git_output_chars.rs`, `baseline_query.rs`.

R23 (the version and floor) is batch 3.

## 4. What stays out

Wuji's test fixtures keep running git directly to build throwaway repositories: they are test setup, not a tool
reading version control, so charter "always true" 1 does not reach them.

## 5. Writes (batch 2: W1-W21 except W4 and W20)

Every write follows section 1, and also:

1. **A write touches only what its question names.** A working copy's own index and files are untouched unless the
   question says so. Object-only writes (marked "objects only") write objects and move no ref. Question 69 names
   the one write git makes beyond its question: the remote-tracking refs a push moves.
2. **Git's own hooks.** A write that makes git run hooks of its own (reference-transaction for a ref move, pre-push
   for a push) lets git run them: that is git's behaviour, not the library running a program. No write here passes
   `--no-verify` or clears `core.hooksPath`, unlike questions 22, 29 and 30. The commit checks (W4) and the
   label hooks read (W20) are batch 3.
3. **Limits.** A write of objects is bounded. A write of refs (52, 53; section 1, rule 7), a write of a working copy's
   files (61-67 and 85), the network writes (68, 69, and question 63's fetch of missing blobs), packing (70),
   question 57's `add` (v1.0.2, section 31), question 56's `replay` (v1.0.3, section 32) and question 32's
   `for-each-ref`, a read (v1.0.5, section 34), run
   with no time limit at all (`GitLimit::Unlimited`), as questions 19 and 25 do:
   the crate has three modes: bounded, bounded and never taken as stuck (an index writer and the signing run;
   section 1, rule 7) and
  unlimited, and no fourth. A write's own small reads (the lock-path reads of
  section 11, question 85's whole-copy check) stay bounded inside an unlimited write. The network writes run with
   `GIT_TERMINAL_PROMPT=0`.
4. **Outcomes are enums.** Each named outcome is a variant of one answer enum, one per file.

### Refs

- **52. `move_refs(dir, moves: &[RefMove]) -> MoveRefsOutcome`** (W1). `RefMove { name: String, expected:
  Expected, new: Option<Revision> }`; `Expected` is `MustNotExist` or `At(Revision)`; `new: None` deletes. All move or
  none does (one transaction). Answers `Moved`, or `Stale { name }` naming the first ref, in the order given, that was
  not at its expected value, with nothing moved. When git refuses the transaction, the refs are read in the order
  given and the first not at its expected value is the `Stale` one; if every ref is at its expected value by then
  (git refused for another reason, such as a held lock or a hook), the answer is `Failed` with git's message, never
  `Stale`. No moves is `Moved` without running git. A name given twice, or `new: None` with `MustNotExist`, is
  `Failed` before git runs. gitio `git_update_refs.rs`, `update_refs_stdin.rs`, `classify_update_refs.rs`.
- **53. `put_on_branch(dir, branch: &str) -> ()`** (W2). Points `dir`'s working copy's HEAD at the existing full ref
  `branch`; files and index untouched. A ref that does not exist is `Failed` before anything moves. mortar
  `crates/folders/src/make/attach_head_request.rs`.

### Commits and trees (objects only)

- **54. `commit_tree(dir, tree: &Revision, parents: &[Revision], message: &str, author: Option<Person>, committer:
  Option<Person>) -> Revision`** (W3). The new commit; parents in order; no hook, no ref moved. `Person` is question
  39's: a date passed back exactly as read keeps the id. An absent person is git's configured identity; author
  and committer are each given or absent on their own. A name or email holding `<`, `>`, a line break or a NUL is
  `Failed` before git runs. Commit signing is always off (`--no-gpg-sign`); question 90 is the same commit signed
  when git's configuration says so (section 27). gitio
  `git_commit_tree.rs`, `commit_tree_request.rs`, `person.rs`.
- **55. `merge_trees(dir, ours: &Revision, theirs: &Revision, base: Option<Revision>, attributes_from: &Revision) ->
  MergeOutcome`** (W5). `Clean { tree }` or `Conflicted { tree, paths }`. Merge attributes are read from
  `attributes_from`, so `merge=union` is honoured from the right commit. A conflicted path may be absent from the
  tree (rename/rename). Without `base`, git's own merge base. gitio `git_merge_tree.rs`, `read_merge_tree.rs`.
- **56. `replay_onto(dir, base: &Revision, tip_ref: &str, onto: &Revision, attributes_from: &Revision) ->
  ReplayOutcome`** (W6). Replays `base..tip_ref` onto `onto`; answers `Moves(Vec<RefMove>)`, ready for question 52, or
  `Conflicted`. Writes commits, moves no ref. **`can_replay(dir) -> bool`** answers whether this git can (the floor
  itself is batch 3). gitio `git_replay.rs`, `read_replay.rs`, `git_replay_available.rs`.
- **57. `files_as_tree(dir, base: &Revision, excludes: &[Exclude]) -> Revision`** (W7). Every file in `dir`'s working
  copy (dir must be its top) that git does not ignore, tracked files and untracked files not ignored, taken into a
  tree that starts from `base`, so paths outside a partial copy's cone keep `base`'s entries. In a partial copy,
  every entry of `base` outside the cone keeps `base`'s value, on disk or not: it is never taken as deleted, and a
  file on disk at its path is never taken over it (section 41). A file on disk outside the cone at a path `base`
  does not hold is taken as any other file is, except under a path `base` holds there as a file, where `base`'s
  entry stands. The reply is never `Failed` for a path outside the cone. The cone is read from the copy's sparse
  patterns (`git sparse-checkout check-rules`, git 2.41), not from its index, so an entry only `base` holds is
  placed too; a copy with `core.sparseCheckout=true` and no sparse-checkout file is broken, and the reply is
  `Failed`; it moves no ref and writes no index. Done by marking `base`'s entries outside the cone skip-worktree in
  the temporary index, then `add --sparse -A` (`--sparse` is older than the write floor; plain `--sparse` without
  the marks drops those entries), then writing `base`'s mode and id back over each of `base`'s entries outside the
  cone, the same list the marking was given (not the index's marks, which the add clears on a file it finds on
  disk), with `update-index --index-info` before `write-tree`. The excludes are left
  out while the files are taken, never removed after. Nothing under an excluded folder, and nothing at an excluded
  path, is taken from the disk or hashed, and every entry `base` holds there stays as `base` has it, on disk or not.
  `Exclude` is:
  - `Folder(String)`: a folder named by one or more path parts (`target`, `node_modules`, `build/out`), at the top of
    the working copy and at any depth below it, with everything under it. A file of that name is not a folder and is
    taken.
  - `Path(String)`: one exact path from the top of the working copy, and only that path, never the paths under a
    folder of that name. So when a file the caller leaves out has replaced a folder `base` holds, that folder's
    files, gone from disk, go from the tree, except, in a partial copy, an entry outside the cone, which keeps
    `base`'s value.

  Each exclude is literal: no character in it is a pattern, `*`, `?`, `[` and `\` included. An exclude with an
  empty, `.` or `..` part, a leading or trailing `/`, or a NUL is `Failed("not a usable exclude: ...")`
  before git runs. On Windows an exclude holding a `\` is `Failed("not a usable exclude: ...")` too: Git for Windows
  reads every `\` in a pathspec as a folder separator, so no pattern can name one, and no file name there holds one.
  The index is untouched. Checked on git 2.56: on a temporary index read from `base`, `add -A -- .` with
  `:(exclude,glob)**/<folder>/**` for each folder and `:(exclude,glob)<path>` for each path, takes exactly this, and
  hashes nothing under an exclude (section 1, rule 4: no `GIT_LITERAL_PATHSPECS` on this run). Outside a bracket class
  the pattern holds no `\`, on any system: each `*`, `?` and `[` is written as a one-character bracket class, `[*]`, `[?]`
  and `[[]`, which matches only itself; a `\` (not on Windows) is `[\\]`; every other character, `/` included, is
  written as it is. In a path, the first character that is not `!`, `^` or `/` is written as a bracket class too
  (`[c]`; `[]]` for a `]`), once, so the pattern has no literal prefix left and git matches it against the whole
  path only, never as a leading folder; `!` and `^` are never bracketed, since `[!` and `[^` open a negated class, nor is `/`,
  which no bracket class matches in a path (so `Path("!/x")` is `!/[x]`).
  Checked on 2.56: `[x]` left out the top file `x` and kept `x/y`; `a[*]b` left out `a*b` and kept `axb`;
  `**/b[[]1]/**` left out `b[1]/f` and `c/b[1]/f` and kept `b1`; `**/w[\\]z/**` left out `w\z/f`; `[b]ig]` left out
  `big]` and kept `bigx`; `![x]` left out `!x`. Two edges git's matching gives, taken as they are: a path holding only `!`, `^` and
  `/` has nothing to bracket, so it is written as it is and also leaves out what is under a folder of that name; and
  git compares a pattern's own text with each path before matching it, so a path whose name is the pattern text
  itself (a top file named `[x]` beside `Path("x")`) is left out too. An exclude starting with `-` is taken as it is (section 1, rule 4); checked on
  2.56, `Folder("-out")` left out `-out/x` and `a/-out/y`, and `Path("-big.bin")` left out the top `-big.bin` only,
  keeping `b/-big.bin`. The cases to test are Designer-Mortar's (`W4-ccvcslib-change-2026-11-29.md`, "The second
  change"), with an exclude of each kind starting with `-`, and on macOS, Linux and Windows an exclude of each kind
  holding `*`, `?`, `[`, `]`, a first `!`, `Path("!/x")`, and a `\` (left out on unix, `Failed` on Windows). gitio `git_snapshot_tree.rs`,
  `snapshot_tree_requests.rs`; Wuji's excludes, mortar `crates/snapshot/src/snapshot_excludes.rs` and
  `literal_exclude.rs`.
- **58. `index_as_tree(dir) -> IndexTreeOutcome`** (W8). `Tree(Revision)`, or `Unmerged(Vec<String>)` when the index
  cannot be written as one tree. Works on a copy; the real index is not changed. gitio `git_index_tree.rs`.
- **59. `tree_with_paths(dir, base: &Revision, from: &Revision, paths: &[String]) -> TreeWithPathsOutcome`** (W9).
  `Tree(Revision)`: `base`'s tree with each path taking its entry from `from`, a path `from` lacks removed; or
  `Refused(TreeWithPathsRefusal)` with gitio's five refusals (Unusable, NotAsStored, Overlap, FolderInFrom,
  FolderInBase), each before anything runs, and no others. A path that is a file in `from` while `base` holds files
  under it is none of the five: git refuses the index write, and the answer is `Failed` with git's message. A
  temporary index, removed on every return. Empty `paths` answers base's tree. Unusable is a path that is empty or
  holds a NUL; a path starting with `-` is taken as it is (section 1, rule 4). Checked on git 2.56: `-x` and `a/-y`
  are read by `ls-tree` after `--` and written or removed through `update-index -z --index-info` as paths. The cases
  to test include Designer-Mortar's (`ccvcslib-q59-q62-q63-2026-11-29.md`, section 2). gitio
  `git_tree_with_paths_typed.rs`, `tree_with_paths_refusal.rs`.
- **60. `message_with_trailers(dir, message: &str, trailers: &[(String, String)]) -> String`** (W21). Text in, text
  out, by git's trailer rules; no repository write, and no configuration read, as question 48. With no trailers git
  still runs and the answer is the message as git formats it. gitio `git_with_trailers.rs`.

### Working copies

- **61. `set_index(dir, tree: &Revision) -> ()`** (W10). Sets `dir`'s index to `tree`, files untouched; a partial
  copy keeps its skip-worktree bits; a repeat is safe. Local edits to the files never stop it, and an unmerged index
  is set to `tree` too. The read is `read-tree --reset --end-of-options <tree>`, with no `-u`. It never looks at the
  files, and it keeps the stat data and skip-worktree bit of each entry `tree` leaves unchanged. Then, in a partial
  copy, each other entry outside the cone (read from the sparse patterns, as question 57 reads them) whose file is
  absent from disk is marked skip-worktree; one whose file is on disk is not, as git's own sparse code clears the
  bit for a present file. `dir` may be any folder of the copy, as before: these runs go from the copy's top
  (`rev-parse --show-cdup`), and a file's presence is tested there. No file is written or removed: `sparse-checkout reapply` is not used, since it deletes an
  out-of-cone file the index now tracks (git 2.56: cone `a`, `b/new` added with `add --sparse` and committed;
  after `--reset`, the reapply removed `b/new` from disk and marked it skip-worktree).

  Checked on git 2.56, with an unstaged edit to a file that `tree` changes:
  - `read-tree -m` refused it: `Entry '<p>' not uptodate. Cannot merge.`
  - `--reset` set the index and left the edit in the file. Only that file was stat-dirty after it.
  - A plain `read-tree` (no `-m`) also set the index, but left every file stat-dirty.
  - On an unmerged index, `-m` refused (`You need to resolve your current index first`), and `--reset` set it.
  - A test: the case above; after `set_index`, `b/new` is still on disk with its bytes and is not skip-worktree,
    and an entry outside the cone with no file is.

  The cases to test include Designer-Mortar's (`ccvcslib-q59-q62-q63-2026-11-29.md`, section 3), with an unmerged
  index. gitio `git_set_index.rs`, `sparse_reapply_requests.rs`.
- **62. `move_working_copy(dir, from: &Revision, to: &Revision) -> MoveOutcome`** (W11). Moves index and files from
  tree `from` to tree `to`, keeping local edits to paths the move leaves alone. `Moved`, or `Refused(paths in the
  way)` with nothing changed. HEAD never moves. Three runs in `dir`, each with no time limit:
  1. **The refresh:** `update-index -q --unmerged --refresh`. It writes only the index's stat data, which records no
     change, so a file only touched (same bytes, new mtime) is not taken for a local edit. `--unmerged` keeps it at
     exit 0 on an unmerged index, which the check then reports.
  2. **The check:** `read-tree --no-sparse-checkout -n -m -u --end-of-options <from> <to>`, a dry run that writes
     neither the index nor a file, with git's plain check whatever the partial settings. Its refusal is `Refused` with
     every path in the way, and the move does not run.
  3. **The move:** `read-tree -m -u --end-of-options <from> <to>`. A refusal here is `Refused` as the check's is.

  Why the check: in a partial copy, git's move only warns about an untracked, not ignored file at a path it adds in
  the cone, then exits 0 having written over it. With the check, an untracked, not ignored file at a path the move
  adds is in the way, in the cone or outside it (where the move itself would have left it). An untracked, not ignored
  file at a path the move removes is in the way too (v1.0.6, section 35), and there the move's own run refuses it as
  the check does (Coord-lib #2329). An ignored file at an added path is written over, as git does. A path outside
  the cone that the move changes, with no file on disk, is not in the way. Checked on git 2.56:
  - The cone holds `a`, and `a/new.txt` is untracked and not on the move's `from`:
    - The move alone printed `error: Path 'a/new.txt' already present; will not overwrite with sparse update.`,
      exited 0 and wrote over the file.
    - The check exited 128 with `error: Untracked working tree file 'a/new.txt' would be overwritten by merge.`
  - The same file at `b/new.txt`, outside the cone: the check exited 128 naming it, and the move alone left it.
  - A tracked file only touched: the check and the move each exited 128 with `Entry '<p>' not uptodate`. After the
    refresh, the check passed.
  - An ignored file at an added path: the check passed and the move wrote over it.
  - A path outside the cone that the move changes: the check passed.
  - An untracked file at a path the move removes (Orc-Wuji #33526, v1.0.6): the check exited 128 with
    `error: Untracked working tree file '<p>' would be removed by merge.` It is `Refused` naming the path, as the
    `would be overwritten` case is. This line is checked on git 2.56 only, not on the 2.46 floor: a git that words
    it otherwise makes question 62 answer an error, never wrong data.

  The cases to test are Designer-Mortar's (`ccvcslib-q59-q62-q63-2026-11-29.md`, section 1). gitio
  `git_folder_move.rs`, `folder_move_requests.rs`, `read_folder_move.rs`.
- **63. `write_paths_from(dir, tree: &Revision, paths: &[String]) -> ()`** (W12). Writes the named paths from `tree`
  into `dir`'s index and files, over local edits. A path `tree` lacks is `Failed` naming it, and then nothing is
  written: the question writes what the tree holds and never removes a file. An empty path, or one holding a NUL, is
  `Failed` before anything runs. A path starting with `-` is written as it is (section 1, rule 4). Checked on git 2.56:
  `ls-tree` and `restore --overlay --source=<tree> --staged --worktree` after `--` wrote `-x` and `a/-y` to the files
  and the index as the tree has them. In a partial clone, the question first finds which of the named paths' blobs
  are missing (two reads, `ls-tree -r` and `cat-file --batch-check`, both with `GIT_NO_LAZY_FETCH=1`; on git before
  2.44 they may fetch, section 1, rule 6) and, when any are, fetches exactly those from the promisor remote
  (`extensions.partialclone`, else the first `remote.<name>.promisor`; only that one) in a git run of its own,
  moving no ref and writing no `FETCH_HEAD`; then it restores, with nothing left to fetch. The same on every system:
  Git for Windows 2.56.1's restore fails on its own lazy fetch. A failed fetch is
  `Failed` with git's stderr, and nothing is written. The cases to test include Designer-Mortar's
  (`ccvcslib-q59-q62-q63-2026-11-29.md`, section 2). gitio `git_write_blob_paths.rs`.
- **64. `make_empty_working_copy(dir, into: &Path, revision: &Revision, branch: Option<&str>) -> ()`** (W13). A new
  working copy at `into` (must not exist, its parent must) at `revision`, on a new branch `branch` (a full ref
  starting with `refs/heads/`; anything else is `Failed` before anything runs) or detached, with no files written so
  its paths can be chosen first (66). gitio `git_worktree_add.rs`.
- **65. `fill_working_copy(dir) -> ()`** (W14). Writes every file of `dir`'s checked-out revision, whatever its
  partial settings, over local edits, and sets the index to that revision, staged entries included. The index ends
  with the stat data of the files written (`checkout-index -u`), so no tracked file shows as changed to `git
  status` or `git diff-files`, with no refresh; untracked files are left as they are; that run takes the index lock (`<git dir>/index.lock`), and a stopped call names that lock as it names
  the `read-tree`'s (section 11). gitio `git_worktree_fill.rs`.
- **66. `choose_paths(dir, paths: &[String]) -> ()`** and **`add_paths(dir, paths: &[String]) -> ()`** (W15). Sets
  (cone mode) or extends the folders a partial copy holds, and writes them. An empty path or one with a line break is
  `Failed` before anything runs. gitio `git_sparse_set.rs`, `git_sparse_add.rs`.
- **67. `remove_working_copy(dir, copy: &Path, even_with_changes: bool) -> ()`** (W16). Removes a working copy and
  its folder. gitio `git_worktree_remove.rs`.

### Remotes and the store

- **68. `fetch_ref(dir, remote: &str, remote_ref: &str, local_ref: &str) -> FetchOutcome`** (W17). Forced fetch of
  one remote ref into one local ref. `Fetched`, or `MissingSource` with the local ref untouched. Remote name rules
  as question 49. gitio `git_fetch_ref.rs`, `classify_fetch_ref.rs`.
- **69. `push_refs(dir, remote: &str, pushes: &[RefPush]) -> Vec<PushOutcome>`** (W18). `RefPush { local:
  Option<Revision>, remote_ref: String, check: PushCheck }` (`local: None` deletes); `PushCheck` is one of:
  - `FastForwardOnly`: makes the remote ref, or moves it only forward, as a push without force does; otherwise
    `NotFastForward`;
  - `MustNotExist`: makes the remote ref only where it is absent; otherwise `Stale`;
  - `At(Revision)`: any move or delete while the remote ref is at that id; otherwise, an absent ref included, `Stale`.
  A push of the id the remote ref already holds is `UpToDate` whatever the check, as git answers it. A delete names
  what it deletes, so it takes `At`: a delete under `FastForwardOnly` or `MustNotExist`, or a ref given twice, is
  `Failed` naming the ref before git runs. No pushes is an empty list with no run and nothing checked, the remote
  name included. One outcome per push, in order: `Pushed`, `UpToDate`, or
  `Refused(PushRefusal)` where `PushRefusal` is `Stale`, `NotFastForward`, `HookDeclined` or `Other(String)` verbatim.
  A push git refused before sending anything (a local pre-push hook) is `Failed` with git's stderr (checked on git). Remote name
  rules as question 49, so `remote` may also be a URL or a path, and the push runs to `remote` as given. Given a
  configured remote's name, git also moves or deletes the local remote-tracking ref (`refs/remotes/<remote>/...`)
  that this remote's fetch refspec maps a pushed ref to, as plain `git push` does, so it shows what the remote now
  holds; git has no option to stop it. Given a URL or a path, the library promises nothing about tracking refs: some
  gits move them for a URL written exactly as a configured remote's URL, some do not (2.53 does not); the library
  never writes one itself. Question 69b (v1.1.0, section 36) is this question answering the remote's messages too.
  gitio `git_push.rs`, `read_push.rs`, `push_lease.rs`, `push_refusal.rs`.
- **70. `pack_store(dir) -> ()`** (W19). Runs git's gc maintenance; `Ok` also when another run holds the lock
  (git skips quietly). gitio `git_maintenance.rs`.

Questions 52, 53 and 69 gain an optional operation label in batch 3 (W20); build them so a later added argument
or setter is the only change.

## 6. The cap on git processes (batch 3; Bob, plan line 36; made to always hold, Bob 2026-12-02)

At most `min(available CPUs, 8)` git processes started by ccvcslib run at once for the user running them. It applies
to every git the library starts, every question, bounded or not, question 74's hook runs included, and it always
holds: no git the library starts runs without a slot, an inherited one (3 below) or a place in the in-process limit
(5 below). When the number of CPUs cannot be read, N is 8. A git waiting on its own hook shares its slot with the
gits that hook's questions start (3 below); they are counted as one.

1. **Slots are lock files.** The slots are files `slot-0` .. `slot-<N-1>` in one folder per user, made on first use:
   `<std::env::temp_dir()>/ccvcslib-git-slots-<uid>/` on macOS and Linux (`<uid>` the user's numeric id), whose
   `temp_dir` can be shared by every user, and `<std::env::temp_dir()>/ccvcslib-git-slots/` on Windows, whose
   `temp_dir` is the user's own. On macOS and Linux the folder is made with owner-only permissions (`0700`), so no
   other user can open its slot files. A process takes a slot by holding an exclusive
   lock on one of those files (`std::fs::File::try_lock`), for exactly as long as the git it
   started runs. For a call with neither a deadline nor a cancel handle (section 11) that ends when git is waited for,
   even if a process git started still holds its output pipe, so such leftovers never starve the cap. The signing run
   of questions 90 and 91 frees its slot so too when unarmed: a signer still holding git's pipe after git exits is not
   a git, and its session's group is still stopped at the total limit (section 27, step 6). For a call with
   either, it ends only when the call's readers of git's output end or its stop finishes (section 11), so no git under
   that stop runs on a freed slot. A wait that fails (the system will not report git's exit) frees the slot only
   after git is stopped: for an armed call its group, as section 11 stops it; for an unarmed call git itself, killed,
   except the signing run of questions 90 and 91, whose own group (its session, or on Windows its job) is stopped
   whatever the call (section 27, step 6).
   The call answers `Failed`. The operating system drops the lock when
   the holder exits, so a crash or a kill leaks no slot. No new dependency.
2. **Taking a slot.** Try each slot once without waiting, starting at a slot chosen from the process id, so callers
   spread out. If all are held, wait for the chosen one by trying it again at short intervals (`try_lock`, never the
   blocking `lock`), so the wait can end at the call's deadline or cancellation (section 11). N is read once per
   process.
3. **A git started inside a git reuses its parent's slot.** The library sets `CCVCSLIB_GIT_SLOT` in the environment of
   every git it starts to the absolute path of the lock file that git holds (`<folder>/slot-3`, say). A process that
   finds `CCVCSLIB_GIT_SLOT` in its own environment (a hook's question, the parent git waiting on that hook) takes no
   slot file `slot-0` .. `slot-<N-1>`: it holds the nested lock file named by the token with `-1` added (`<folder>/slot-3-1`), made on
   first use, checked as a slot file is (5 below) and in the same folder, waiting for it as in 2 when another of the
   hook's processes holds it, and sets `CCVCSLIB_GIT_SLOT` to that nested file's path for the git it starts, so a
   hook of that git nests one level deeper (`slot-3-1-1`). So a parent's slot runs one git at a time at each depth,
   and every depth below waits on the one above it to be waiting on its hook: no overrun, and no deadlock, since a
   process waits only on a lock one level below every lock its own ancestors hold. The name does not start with
   `GIT_`, so the hook scrub (`git_env_removes`) keeps it. `CCVCSLIB_IN_GIT` is no longer set or read. Question 74's
   two hook runs take a slot like every other git, and the hook's own questions reuse it.
4. **The wait is not a stall.** The stuck and total limits (`git_limit_bounds`) start when git starts, after the slot
   is taken. The caller's deadline (section 11) covers the wait too.
5. **The in-process limit.** A slot folder or slot file (a nested one included) that cannot be used (not creatable,
   not lockable, or on macOS and Linux not the user's own) is not a failure: the call takes a place in the process's
   own limit instead, a count of N places shared by every thread of the process (1 place for a process that holds an
   inherited token, 3 above), waiting for a free one as in 2. It holds the cap within the process; across processes
   only the lock files can, and the call never runs uncapped. The folder is not the user's own when it is owned by
   another user, open to others (any group or other permission bit), or a link, checked without following it. On
   macOS and Linux each slot file, for a try or for the wait, is opened without following a link (`O_NOFOLLOW`) and
   then checked on its open handle (`File::metadata`), so the file checked is the file locked: it is the user's own
   only when it is a regular file owned by the user, open to no one else, with one link. An inherited token naming a
   file outside the user's slot folder is not used, and the process holds one in-process place, as for a nested file
   it cannot use. A git that holds an in-process place, not a file, gets `CCVCSLIB_GIT_SLOT=in-process`: a process
   that finds that value holds one in-process place for each git it starts (and passes the same value on), so its
   hook's questions run one at a time per process, wait on nothing the parent holds, and never take a slot file `slot-0` ..
   `slot-<N-1>` nor a process limit of N in-process places of their own. The cap must never be why a question gets no answer.
6. **Same on macOS, Linux and Windows** (charter, always true 3): `File::try_lock` is advisory `flock` on Unix and
   `LockFileEx` on Windows; both are dropped on exit.
7. **No override.** No environment variable or setting changes N. A test that needs to see the cap counts held
   slots by trying the lock files.
8. **Tests.** N gits across processes; a hook whose questions run while its parent git holds the slot (they finish,
   and hold the nested file, not a slot file `slot-0` .. `slot-<N-1>`); two such questions at once in one hook (one at a time); an
   unusable slot folder with more than N calls on threads of one process (never more than N at once); question 74's
   hook runs holding a slot.

The toolchain must have `File::try_lock` (stable since Rust 1.89); `Cargo.toml` states `rust-version = "1.89"`.

## 7. The version floor (batch 3)

- **71. `system_version(dir) -> SystemVersion`** (R23). `SystemVersion { found: String, meets_write_floor: bool }`:
  the version git reports (`2.46.0`, vendor suffixes kept in `found`, ignored in the comparison), and whether it is
  at least the write floor, **2.46.0**. Three reads and question 60 need a version under the write floor, so
  `meets_write_floor` true is enough for them; false does not refuse them, and a caller may compare `found` with a
  question's own floor: 44 needs 2.40 for `GIT_ATTR_SOURCE` (below it git ignores the variable silently
  and the working copy's attributes would shape the id); 47 needs 2.31 for `rev-parse --path-format=absolute`; 48
  and 60 need 2.32 for `GIT_CONFIG_GLOBAL` (below it git ignores the variable silently and the user's own
  configuration would shape the trailers). The other reads (31-51) need no floor. None of the four checks the version
  itself: below its floor its answer may be wrong, and the caller asks 71 once, as for the writes. Writes 55, 56 and
  the label reaching reference-transaction hooks (73) need it: 2.43 for merge attributes from a commit, 2.44 for replay with them,
  2.46.0 for git sending a symbolic-ref write to the reference-transaction hook. Question 63's fetch of missing blobs
  uses `fetch --stdin` (git 2.29) and `fetch.negotiationAlgorithm=noop` (git 2.37), both under the write floor
  (from git's release notes). A version string that cannot be read
  is `Failed`. A write does not check the floor itself; the caller asks 71 once. gitio `version_floor.rs`,
  `version_require_floor.rs`.

## 8. The operation label (batch 3, W20)

- **72. `OperationLabel { name: String, value: String }`.** One environment variable the library sets on the git a
  write starts, so the hooks git runs during it can read it. Questions 52, 53, 69 and 69a take
  `label: Option<&OperationLabel>` as their last argument. `None` sets nothing and removes nothing: the library knows no label name.
- **73. Which names are allowed.** `name` is 1 to 64 characters of `A-Z`, `0-9` and `_`, starting with a letter, and
  does not start with `GIT_` or `CCVCSLIB_`, and is not one of `PATH`, `HOME`, `IFS`, `SHELL`, `ENV`, `BASH_ENV`,
  `LD_PRELOAD`, `LD_LIBRARY_PATH`, `DYLD_INSERT_LIBRARIES`, `DYLD_LIBRARY_PATH` or any name starting with `LD_` or
  `DYLD_`. `value` holds no NUL and no line break. Anything else is `Failed("label not allowed")` before git runs.
  The label is checked only when the question would run git: question 52 with no moves is `Moved`, and question 69
  with no pushes an empty list, whatever the label; so is question 69a.
  Wuji's `MORTAR_OP` passes. The name is the caller's; the library knows no particular one. Checked on git: the
  label reaches the reference-transaction hook of a ref write and the pre-push hook of a push.

## 9. Commits with the repository's hooks (W4)

Bob's answer to CCV-WUJI-HOOKS (2026-11-28, through creator): git runs its own hooks as part of committing; the
library never finds, lists or runs a hook itself. Bob's answer to W4-HOOKS (2026-11-29, mortar #5932, through
Designer-Mortar): the commit with hooks is made Wuji's way, from a tree with no working folder touched, with git
running pre-commit and commit-msg (`git hook run`) against a private index holding that tree, and `commit-tree`
making the commit. It replaces the plain `git commit` this section first had. Bob, 2026-12-02 (creator #505): the
commit includes what a pre-commit hook stages, as git does.

- **74. `commit_with_hooks(dir, tree: &Revision, parents: &[Revision], message: &str, author: Option<Person>,
  committer: Option<Person>) -> HookedCommit`** (W4). The commit question 54 makes of the same arguments, made only
  once the repository's pre-commit and commit-msg hooks have run on it and neither refused, with the tree as
  pre-commit left the private index and the message as commit-msg left it. `HookedCommit` is `Committed { commit: Revision, message: String }` (the message as committed,
  so the caller can read its trailers) or `Refused { hook: CommitHook, exit: i32, output: String }`; `CommitHook` is
  `PreCommit` or `CommitMsg`.
  1. **Before anything runs:** question 54's refusals (a tree or parent not a full id, a person refused, a message
     holding NUL).
  2. **The private index.** A temporary index (as questions 57 and 59 use one, named by an absolute path, removed on
     every return) is set to `tree` as question 61 sets an index: a `tree` that is not a tree's id is `Failed` before
     anything is written; then the read, and in a partial copy (`core.sparseCheckout` true) the skip-worktree marks
     question 61 sets, so the paths outside the cone that are absent from disk are skip-worktree, with a sparse index
     or without, and a hook's `git status` shows none of them deleted. A bare repository gets a plain `read-tree --end-of-options <tree>` only:
     `--reset` and `-m` each need a working copy (on git 2.56, in a bare repository, each exited 128 with `this
     operation must be run in a work tree`), and a fresh private index has no stat data to keep. `dir`'s own index
     and files are not
     written.
  3. **pre-commit:** `git hook run --ignore-missing pre-commit` in `dir`, with `GIT_INDEX_FILE` naming the private
     index. Git finds the hook (`core.hooksPath`, relative or not, else the common store's `hooks/`), skips one that is
     missing or not executable, and runs it at the top of the working copy (a bare repository: its git dir) with no
     stdin, so a hook that reads the staged files reads `tree`'s. HEAD stays `dir`'s own.
  4. **commit-msg:** `message`, byte for byte, in a temporary file (named by an absolute path, removed on every
     return), then `git hook run --ignore-missing commit-msg -- <file>` the same way. The message is then the file as
     the hook left it, byte for byte, with no cleanup by git; a file that cannot be read back, is not UTF-8 or holds a
     NUL is `Failed`.
  5. **A refusal:** a hook run that exits non-zero is `Refused` naming its hook, with git's exit code, which is the
     hook's own (a hook killed by a signal is 128 plus the signal, and git adds a "died of signal" line to the output),
     and the output: the run's stdout, then its stderr, as text, any bytes that are not UTF-8 replaced. `git hook run`
     sends a hook's stdout to its stderr, so both arrive there in the order the hook wrote them. Nothing is committed,
     and after a refusing pre-commit, commit-msg does not run. A hook run that ends with no exit code is `Failed`.
  6. **The commit:** otherwise `write-tree` writes the private index as the hooks left it (bounded), and
     `commit-tree` as question 54 (bounded, signing off, no hook; question 91 is the form that signs, section 27)
     makes the commit of that tree and `parents` with the
     hooked message, `author` and `committer`, and the answer is `Committed`. With no hook staging anything, that
     tree is `tree`. A private index the hook left unmerged, or `write-tree` failing, is `Failed` with git's message,
     and nothing is committed.
  - **What it never does.** It moves no ref, writes no index and no file of `dir`'s, and runs no other hook (no
    prepare-commit-msg, no post-commit; no post-index-change, since the private index is set with hooks off;
    commit-tree moves no ref, so no reference-transaction). The commit holds
    the private index as pre-commit left it, as `git commit` commits the index as pre-commit left it: a hook's `git
    add` (which writes the private index, named by `GIT_INDEX_FILE`) is in the commit; a hook's edit to the files that
    it does not stage is not, as with git. The hook's `git add` also writes the file it read into the store; `dir`'s own
    index is not written. What a hook writes beyond that is the hook's own doing.
  - **The hooks' environment.** The two hook runs give the hooks the environment below, not the library's reading
    settings: the removal of inherited git variables every run gets (section 37), `GIT_TERMINAL_PROMPT=0`, `CCVCSLIB_GIT_SLOT`
    (section 6.3), `GIT_INDEX_FILE` and the private index's own settings, and `GIT_EDITOR=:`, which is what
    `git commit -m` gives its hooks for a message given on its command line (checked on 2.56). They do not get `LC_ALL=C` (the
    caller's locale is kept: a hook's output is for a person), `GIT_OPTIONAL_LOCKS=0`, rule 9's variables or
    `GIT_LITERAL_PATHSPECS` (section 1, rules 4 and 9): a hook reads the repository as plain git shows it, and its
    pathspecs are its own. Wuji's own runner works the same way.
  - **Limits and the cap.** Setting the private index and the two hook runs have no time limit
    (`GitLimit::Unlimited`): how long a hook runs is the repository's. `write-tree` and commit-tree are bounded, as question
    54's. Every run takes a slot, the hook runs included, and the hooks' own questions reuse that slot (section 6.3).
  - **Floor.** `git hook run` is older than the write floor (2.46.0, section 7), so it needs no floor of its own; the
    caller asks question 71 once, as for every write.
  - The cases to test are Designer-Mortar's (`W4-ccvcslib-change-2026-11-29.md`, "Tests that prove it"), with: a
    hook killed by a signal, a hook that `git add`s a file (in the commit, and `dir`'s index unchanged), a hook that edits a
    file without staging it (not in the commit), a hook that leaves the private index unmerged (`Failed`), and the hooks' environment above.
    gitio `git_commit_hooks.rs`, `run_hook.rs`, `git_hook_folder.rs`; Wuji's commit-hook rules quoted at the end of
    `ccvcslib-questions-from-wuji-2026-11-28.md`.
- **`commit_index` (question 30) loses its switch.** `CommitHooks` goes, and `commit_index(dir, name, email,
  message)` is question 30 as it was before question 74 (Tao's baseline: `--no-verify` and `core.hooksPath` emptied,
  so no hook runs). A plain `git commit` with the repository's hooks is not built: a commit with hooks asks 74.

## 10. Index entries (Jin, milestone 4)

Asked by Orc-Jin (codeteam-jj #23190): jin's runners run their own `git ls-files -s` for each index entry's mode and
object id, which question 15's `TrackedEntry` does not answer. A new question, so `TrackedEntry` keeps its fields.

- **75. `index_entries(dir) -> Vec<IndexEntry>`**. Every entry of the index of `dir`'s working copy, whatever folder
  of it `dir` is, in the index's order, each as git records it: an unmerged path gives one entry per stage it has.
  `IndexEntry { path: PathBuf, kind: RevisionEntryKind, id: Revision, stage: u8 }`: `path` relative to the top of the
  working copy, on unix the bytes git printed as they are (as question 15's); `kind` from the entry's mode as question
  15 reads it (100644 `File`, 100755 `ExecutableFile`, 120000 `Link`, 160000 `NestedRepository`; any other mode is
  `Failed`); `id` the object the entry records; `stage` 0 for a merged path, 1 to 3 for an unmerged path's base, ours
  and theirs. A read: section 1's rules 6, 7 and 9 hold. A partial copy's entries outside its cone are listed, a
  sparse index expanded as git does for `ls-files` without `--sparse`. One run, `ls-files -s -z --full-name`, from
  the top of the working copy. Checked on git 2.56: a conflicted path printed stages 1, 2 and 3 beside a merged
  path's stage 0, each as `<mode> <id> <stage>\t<path>`.
  - Tests: a file, an executable file, a link and a nested repository, each with its id; a conflicted path's three
    stages; a partial copy's paths outside its cone; a path with a newline (unix); `dir` a folder below the top.

## 11. Deadlines and cancellation (Bob, 2026-12-02)

Every call can be given a deadline and a cancellation handle; past either, it stops its git and answers so.

- **The types.** `CallControl` is plain: `CallControl::default()` (no deadline, no handle: the call behaves as before
  this section), `.deadline(Duration)` and `.cancel(&CancelHandle)`, each returning the control (and the two limit
  settings of section 50, `.stuck_limit(Duration)` and `.total_limit(Duration)`). `CancelHandle` is
  `Clone + Send + Sync`; `CancelHandle::new()`, `cancel()` (from any thread, any number of times) and
  `is_cancelled()`. `Stop` is `DeadlinePassed` or `Cancelled`.
- **How a call gets them.** `GitVcs::under(&self, control: CallControl) -> GitVcsUnder`: a `GitVcs` with that control,
  which implements `Vcs` (and so every capability, section 12) and `GitVcs`'s own methods, each call under `control`.
  `GitVcs` itself keeps its one field and its behaviour, so `GitVcs { policy }` and `GitVcs::default()` build as
  before. Every question takes it, the network ones (49's `remote_refs`, 68, 69) included.
- **What the deadline covers.** The deadline runs from the moment the method is called, over everything the call
  does: each wait for a slot or a place (section 6), every git run, and the work between them. The question's own
  limits (section 1, rule 7; `GitLimit`) still apply inside it; the deadline never lengthens them (only the limit settings of section 50 change them). A deadline of zero
  answers `Stop::DeadlinePassed` before anything runs; so does a handle already cancelled (`Stop::Cancelled`).
- **When it passes, or the handle is cancelled.** The wait for a slot ends; a running git is stopped and waited for,
  with every process it started (its hooks and theirs): each git of a call with a deadline or a cancel handle runs in
  a group of its own (on macOS and Linux its own process group; on Windows a job object), and the stop goes to the
  whole group. A git started under a hook (it inherits the slot token, section 6) stays in its parent's group, so the
  parent's stop reaches it; it has no group of its own, so its own call's stop, give-up (section 1, rule 7) or failed
  wait (section 6, item 1) stops that git alone, never its parent's group. The signing run of questions 90 and 91 is
  the exception: it starts a session of its own even under a hook, so it leaves the parent's group and the parent's
  stop does not reach it, and its own call's stop, its limit, a failed wait or a failed read of its output stops its
  own session's group (section 27, step 6). A git of a call with neither can never be stopped and starts as it
  always has, except the signing run of questions 90 and 91, which always starts in a group of its own and is
  stopped with it at its limit, at a failed wait and at a failed read of its output (section 27, step 6). On macOS
  and Linux the group is sent `SIGTERM` first, so git removes its own
  lock files (`index.lock`, a ref's `.lock`) as it does on that signal, and is killed if any of it still runs one
  second later; on Windows the job is ended. The call then stops reading the git's output and answers; a reader left
  waiting on a pipe that a process outside the group still holds is left to end on its own and never delays the
  answer. Its slot is
  freed and the call's temporary files and indexes, with their lock files, are removed, as on every return. The answer
  is `Err(VcsError::Stopped { stop: Stop, locks_left: Vec<PathBuf> })`, a new variant, never `Unavailable` or
  `Failed`. The deadline and the handle are checked again when the call has its answer: a stop found then makes the
  answer `Stopped`, whatever it was, except a `Failed` from a failed wait (section 6, item 1), which stays `Failed`
  and names no locks.
- **Lock files a stopped git leaves in the caller's repository.** A killed git (on Windows always, on macOS and Linux
  when `SIGTERM` was not enough) can leave its `.lock` files, and the next write to that file then fails. Before
  each git run that can write the caller's repository, the library notes which of that run's lock paths exist: the
  `.lock` of each index it writes (`index.lock` of `dir`'s own; `commit_index` names it too, since `git commit`
  holds it), of each ref it moves or creates and of `packed-refs` for every run that writes a ref, of `shallow` for
  a fetch, of `packed-refs` for `pack_store` (its gc packs refs; the loose refs it deletes while packing keep their
  values and cannot be known before the run, so their locks are not named), for `make_empty_working_copy` of the
  new worktree's `HEAD` (in the common dir, under `worktrees/<name>/`) and its branch, and of `config` for `make_repository` on a folder that is already a repository; for `sparse_off`, `index.lock` and
  the `.lock` of each config file its `disable` writes (`config` in the common dir, `config.worktree` in the
  worktree's own git dir). A push names the local
  tracking refs its remote's fetch refspecs map each pushed ref to. A per-worktree ref (`HEAD`, `refs/bisect/`,
  `refs/worktree/`, `refs/rewritten/`) locks in the worktree's own git dir; every other ref, `packed-refs`,
  `shallow` and `config` in the common dir. An armed call may make up to four more bounded reads to find these
  paths. After a stopped run is waited for, each of those lock paths that is
  present now and was absent before the run started is named in `locks_left`, absolute paths, and none is removed:
  the run may have finished with that path and released its lock before the stop, and another git may have taken
  the lock since, so no lock there can be shown to be the stopped git's, and removing a live git's lock would break
  its write. On macOS and Linux `SIGTERM` lets git remove its own locks first, so `locks_left` names only what is
  still there; on Windows it names every new lock. The caller, who knows whether any other git works in that
  repository, decides. Locks of a run that was not stopped are git's own, never touched. A git killed after its
  wait failed (section 6, item 1) is a fault, not a stop: the call answers `Failed` and names no locks; the caller
  reads the state again, as after a stop. A remote's locks (a push) are the remote's. A call checks the deadline and the
  handle at least every 50 ms while it waits or runs.
- **What a stopped write leaves.** What git had written before the stop stays (objects, a ref already moved, files
  already written, a push the remote already took); the answer says only that the call was stopped, so the caller
  reads the state again before going on. A question that makes several runs starts no further run once stopped.
- **Hooks.** A hook's own questions get no deadline from their parent: they are a new caller. When the parent's git
  is stopped, its hook and the hook's own gits are stopped with it (above), so no git keeps running on a slot the
  stop has freed (section 6.3).
- **Tests.** A deadline that passes while waiting for a slot (all N held): `DeadlinePassed`, no git started; one that
  passes while a git runs (a slow hook or a blocked read): `DeadlinePassed`, the git gone, its slot free, no lock file
  left on macOS and Linux; on Windows a write killed while it holds `index.lock`: the lock kept and named in
  `locks_left`; a lock present before the run: kept and not named; a handle cancelled from another thread: `Cancelled`; a network call against a remote that
  never answers: `DeadlinePassed`; `CallControl::default()` answers as `GitVcs` does.

## 12. Capability traits (Bob, 2026-12-02)

`Vcs` keeps every method and stays what `GitVcs` implements, so every caller that names `Vcs` builds unchanged. Five
capability traits each declare part of its methods, with the same signatures and docs, each with the default body
`Err(VcsError::Unavailable)` that `Vcs`'s has (section 1, rule 1), so a double writes only the methods its test asks, and every `Vcs` is each of
them (a blanket `impl<T: Vcs + ?Sized> VcsReads for T`, and so on, each method calling `Vcs`'s), so `Vcs` is their
union. A caller that needs one capability bounds on that trait (`fn f(vcs: &impl VcsReads)`), and a test double
implements only the capability its code uses; a double's own `impl VcsReads for Double` builds beside the blanket impl,
as `Double` is not a `Vcs` (checked with rustc 1.95 across two crates). A caller does not bring `Vcs` and a capability
trait into scope together where it calls a method on a concrete `GitVcs`: both name the method, and rustc asks which.

The split, by question:
- **`VcsRemotes`:** `remote_refs`, `remote_push_urls` (49), `fetch_ref` (68), `push_refs` (69), `push_refs_atomic` (69a),
  `push_refs_with_messages` (69b), `push_refs_atomic_with_messages` (69c).
- **`VcsHooks`:** `hooks_folder` (47), `commit_with_hooks` (74), `commit_with_hooks_signed_if_configured` (91).
- **`VcsWorkingCopies`:** making and changing working copies: `make_working_copy_at` (19), `make_repository` (22),
  `copy_repository_at` (25), `set_index` (61), `move_working_copy` (62), `write_paths_from` (63),
  `make_empty_working_copy` (64), `fill_working_copy` (65), `choose_paths`, `add_paths` (66), `remove_working_copy`
  (67), `sparse_off` (85).
- **`VcsWrites`:** objects, refs and the index: `record_nested_repository` (23), `track_paths_with_kinds` (24),
  `stage_all` (29), `commit_index` (30), `move_refs` (52), `put_on_branch` (53), `commit_tree` (54), `merge_trees`
  (55), `replay_onto` (56), `files_as_tree` (57), `index_as_tree` (58), `tree_with_paths` (59), `pack_store` (70), `write_blob` (76), `tree_of_entries` (77),
  `commit_tree_signed_if_configured` (90).
- **`VcsReads`:** every other method: questions 1 to 18, 20, 21, 27, 28, 31 to 46, 48, 50, 51, `can_replay` (56),
  `message_with_trailers` (60), `system_version` (71), `index_entries` (75), `commit_signature` (78), `is_sparse`
  (79), `tracks_path` (80), `ignore_rule_files_by_role` (81), `worktree_link` (82), `folder_ignored_files` (83),
  `sparse_leaves_out` (84), `head_watch_paths` (86), `file_kind_settings` (87), `uncommitted_diff_as_stored` (88), `folder_ignored_folders` (89)
  and `config_origin` (92).

A question added later goes in `Vcs` and in the one capability its kind names.

## 13. The systems it runs on (Bob, 2026-12-03, creator #888; Bob, 2026-12-11, creator #1959; Bob, 2026-12-23, creator #4274)

The crate runs on macOS on Apple silicon (`aarch64-apple-darwin`), Linux and Windows. Intel Macs
(`x86_64-apple-darwin`) are not supported: nothing is built, checked or published for them, and a failure on one is
not a defect. Linux and Windows keep every target they have, `x86_64` included, and tags and releases already made
stay as they are. No Unix-only call goes in without its Windows form, and the rules above
that name a system hold as written. A test that cannot hold on a system (a `\` in a file name on Windows, a link
where links are off) is written for the systems it holds on, with the reason in the test. Which machines run the
suite, and when, is the team's own testing (Bob, creator #1959: "Our testing protocol is nobody else's business")
and is not set here.

## 14. All-or-none push, blobs and trees from bytes, signatures (milestone 4; creator #555, 2026-12-02)

Asked by Orc-Mortar (codeteam-jj #23402, #23434; Wuji's publish and evidence record) and Orc-Tao (codeteam-jj #23416;
Tao's approvals by signature), through creator acting for Bob. Each is a new method, so no signature changes.

- **69a. `push_refs_atomic(dir, remote: &str, pushes: &[RefPush], label: Option<&OperationLabel>) -> Vec<PushOutcome>`**
  (`VcsRemotes`; the label added after v0.5.0, section 8). Question 69 with all its rules, its label included, checks, refusals before git runs and outcomes, made as one all-or-none push (`git push
  --atomic`): either every ref moves, or none does. When any push is refused, each push git did not refuse for its
  own reason is `Refused(Other("atomic push failed"))`, git's words verbatim, and the remote holds what it held. A push whose
  ref already holds the pushed id is `UpToDate` there too, as git prints it (`[up to date]`): the ref is where the
  caller asked, so there is nothing to retry. A
  remote that cannot push atomically is `Failed` with git's message, and nothing is pushed ref by ref. Checked on
  git 2.56: with one stale lease of two, git printed `[rejected] (stale info)` for that ref and `[rejected] (atomic
  push failed)` for the other, exited 1, and the remote kept both; with both leases good both moved; against a
  remote with `receive.advertiseAtomic false` it exited 128 with `fatal: the receiving end does not support --atomic
  push`. Tests: those three, and a delete under `At` beside a move. Question 69c (v1.1.0, section 36) is this
  question answering the remote's messages too.
- **76. `write_blob(dir, bytes: &[u8]) -> Revision`** (`VcsWrites`). Stores `bytes` as a blob in `dir`'s repository,
  exactly as given, no filter, attribute or line-ending conversion, and answers its id (`git hash-object -w
  --no-filters --stdin`, the bytes on stdin). Empty bytes store the empty blob. Bounded, as question 54. Tests: bytes
  with a NUL, CR LF and no final line feed read back the same through question 14.
- **77. `tree_of_entries(dir, entries: &[TreeEntryAt]) -> Revision`** (`VcsWrites`). Writes the tree holding exactly
  `entries`, folders made from the paths' parts, and answers its id. `TreeEntryAt { path: String, kind:
  RevisionEntryKind, id: Revision }`; `kind` is `File`, `ExecutableFile`, `Link` or `NestedRepository` (`Folder` is
  `Failed("not a usable entry: ...")`), and `id` a full id (section 1, rule 3). Refused before git runs, `Failed("not a usable entry: ...")`: a
  path that is empty, holds a NUL, has a leading or trailing `/` or an empty, `.` or `..` part; a path given twice;
  a path that is also a folder of another entry. A path starting with `-` is taken as it is (it goes on stdin). No
  entries answer the empty tree. Made as question 59 makes its trees: a temporary index (absolute path, removed on
  every return), `update-index -z --index-info` with the entries on stdin, then `write-tree`; `dir`'s own index is
  not touched. An `id` the store lacks is `Failed` with git's message. Checked on 2.56:
  `mktree` refuses a path with a `/`, so it is not used. Tests: Wuji's record (`evidence.json` and an attachment
  under a folder), each kind, each refusal, an absent blob.
- **78. `commit_signature(dir, commit: &Revision) -> CommitSignature`** (`VcsReads`). The verdict git gives
  `commit`'s signature, by the repository's own settings (`gpg.program`, `gpg.ssh.allowedSignersFile` and the rest):
  `CommitSignature { verdict: SignatureVerdict, signer: Option<String>, key: Option<String> }`, read from `git log -1
  --no-walk --no-show-signature --format=%G?%x00%GS%x00%GK --end-of-options <commit> --`
  (`--no-show-signature`, so a `log.showSignature` setting adds nothing to the output; `--`, as question 39) (an empty field is None). `SignatureVerdict` is
  `Good` (`G`), `Bad` (`B`), `GoodUnknownValidity` (`U`), `GoodExpiredSignature` (`X`), `GoodExpiredKey` (`Y`),
  `GoodRevokedKey` (`R`), `CannotCheck(String)` (`E`, with git's stderr) or `Unsigned` (`N`). Git prints `N` also
  for a signed commit it cannot check (checked on 2.56: an ssh-signed commit with no allowed-signers file gave `N`
  and `error: gpg.ssh.allowedSignersFile needs to be configured and exist for ssh signature verification`), so
  `N` is `Unsigned` only when the commit holds no `gpgsig` or `gpgsig-sha256` header (as question 39 reads the
  headers); otherwise it is `CannotCheck` with git's stderr. A read (section 1, rules 6, 7 and 9): it answers for
  the stored commit; bounded. An unknown commit is `Failed`, and an id that is not a commit's (a tag's included) is
  `Failed("not a commit")`, as question 39 answers it: a tag's own signature is not its commit's, so the question
  never answers one for the other. A signer or key that is not UTF-8 is `Failed`, as question 39's text fields;
  `CannotCheck` carries git's stderr as it is, bytes that are not UTF-8 replaced. Checked on 2.56: with the allowed-signers file, `G`,
  the signer's principal and the key's `SHA256:` fingerprint. Tests: unsigned; ssh-signed and allowed (`Good`);
  ssh-signed with no allowed-signers file (`CannotCheck`); signed by a key not allowed (checked on 2.56: `U`, the key's fingerprint, no signer); a
  tag's id (`Failed`); a commit whose bytes were
  changed after signing (`Bad`).

## 15. What Tessera asks for its Done 9 (v0.6.3; Bob, 2026-12-07)

Asked by Orc-Tessera (codeteam-jj general log, 2026-12-07 15:01, 16:58 and 21:06) and Designer-Tessera
(Q-done9-teardown-vcs), through creator acting for Bob: every question Tessera asks version control goes through
ccvcslib. Each is a new method in `VcsReads` (section 12), so no signature changes and no caller breaks. Where the
answer is in files, no git runs: question 79 reads files where it can and runs one git read where it cannot; 82
reads files only; and 81 reads its exclude files' places from files and runs git only for `core.excludesFile`.

- **79. `is_sparse(dir) -> bool`.** Whether `dir`'s working copy leaves any tracked path out of its working tree: true
  when its index holds an entry marked skip-worktree (a sparse index's folder entries included), false otherwise,
  and false when there is no index file. This is what a sparse checkout leaves behind; the `core.sparseCheckout`
  setting and the `info/sparse-checkout` file are not read, since both outlive `git sparse-checkout disable`. When
  `dir` has its own `.git` (a folder, or a pointer file followed as question 5 follows it), the index file
  `<git dir>/index` is read directly, no git run: versions 2, 3 and 4 (version 2 holds no skip-worktree mark, so
  it answers false), entries read through to the first marked one; ids of the repository's hash length (SHA-1 or
  SHA-256, from `extensions.objectFormat` in the common dir's `config`, `[extensions]` section only). Anything the
  reader does not handle (another version, a split index's `link` extension, a hash length it cannot tell, a short
  or broken file) and a `dir` with no `.git` of its own are answered by one read instead, `git ls-files -t -z -- :/`,
  true when any line is tagged `S`. Tests: a full copy (false); a cone copy with a folder left out (true); after
  `sparse-checkout disable` (false, the patterns file still there); a sparse index, `index.sparse=true` (true);
  index version 4; a linked worktree; a SHA-256 repository; `core.splitIndex=true` (answered by the read, same as
  the file); a new repository with no index (false); each file answer matching `ls-files -t` on the same copy.
- **80. `tracks_path(dir, path: &str) -> bool`.** Whether `dir`'s index tracks `path`, a `/`-separated path from
  `dir`: true when it holds `path` itself or any path under it as a folder, whole parts only (`a` matches `a` and
  `a/b`, never `ab`), entries left out of the working tree included. One read, `git ls-files -z --cached -- <path>`
  with `GIT_LITERAL_PATHSPECS=1`; any output is true. An empty path, an absolute one, or one with an empty, `.` or
  `..` part is `Failed("not a usable path: ...")` before git runs; a path starting with `-` is taken as it is
  (section 1, rule 4). Bounded. Tests: a tracked file, a folder of tracked files, a sibling sharing a prefix (`ab`
  for `a`: false), an untracked file (false), a path left out of a cone copy (true), a path starting with `-`.
- **81. `ignore_rule_files_by_role(dir) -> Vec<IgnoreRuleFile>`.** The ignore-rule files for `dir`'s working copy, in
  reading order, each with its role. `IgnoreRuleFile { path: PathBuf, role: IgnoreRole }`, and `IgnoreRole` is:
  - `WorkingCopyExclude`: `<git dir>/info/exclude` of a linked worktree's own git dir, which question 5 names and
    git does not read.
  - `RepositoryExclude`: `<common dir>/info/exclude`, the one git reads. For a working copy whose `.git` is a
    folder, the git dir is the common dir, so this is its one exclude entry and no `WorkingCopyExclude` is given.
  - `ExcludesFile`: `core.excludesFile`, read as question 5 reads it.

  The common dir is the git dir unless `<git dir>/commondir` exists: its first line, trailing whitespace dropped,
  joined to the git dir when relative, `.` and `..` removed by name (no link followed). Paths are given whether or
  not the files exist; with no `.git` of its own, `dir` gets only the `ExcludesFile` entry. A failure to read the
  configuration is an Err only when no exclude entry is given. Question 5's `ignore_rule_files` is unchanged. Tests:
  a main working copy (`RepositoryExclude`, then `ExcludesFile`); a linked worktree (`WorkingCopyExclude`,
  `RepositoryExclude` in the main repository's git dir, then `ExcludesFile`); a rule in the common exclude that git
  applies in the linked worktree (`git status` hides the file), proving the role.
- **82. `worktree_link(dir) -> WorktreeLink`.** What `dir`'s own `.git` entry says, read from files only, so it
  answers where git fails, as in a half-removed worktree. `WorktreeLink` is:
  - `Absent`: nothing at `dir/.git` (the entry's own metadata, links not followed, reports it missing).
  - `Folder`: a folder there (a link to one included).
  - `Linked { admin: PathBuf, common: Option<PathBuf> }`: a file there whose first line, trailing whitespace
    dropped, is `gitdir: ` and a target. `admin` is the target, joined to `dir` when relative, `.` and `..` removed
    by name (no link followed). `common` is `<admin>/commondir`'s first line, read and joined to `admin` the same
    way; `None` when that file cannot be read or its first line is empty. Neither folder is checked to exist.
  - `Unknown`: something is there that is none of these (a link whose target cannot be reached, an unreadable
    file, a first line that is not `gitdir: ` and a target, an entry that is neither file nor folder). It is
    present, never `Absent`.

  Tests: a main working copy (`Folder`); a linked worktree (`Linked`, both folders as git made them); the same
  after its admin folder is removed (`Linked`, `common` None); a relative `gitdir:` with `..` under a linked
  parent folder (resolved by name); no `.git` (`Absent`); a dangling `.git` link and a `.git` file of other text
  (`Unknown`).

## 16. What Jin asks for ccjin (v0.6.4; Bob, 2026-12-08, creator #986)

Asked by Jin (#26263, #26388) and the runners (#6265, #6421), through Ccvcslib-Orc (#989). Both are new methods in
`VcsReads` (section 12), so no signature changes and no caller breaks. Neither runs git: each reads files only, so
neither takes a slot (section 6) and neither has a git to stop, and section 1's rules 6, 7 and 9 do not apply.
Under `GitVcs::under` (section 11), a deadline of zero or a handle already cancelled answers its `Stop` before
anything is read, as question 82 does; past that point a deadline or a cancel has nothing to stop. Both
match paths by git's ignore-pattern rules (gitignore(5), git 2.56), written once inside the crate and shared:
- blank lines and lines starting with `#` match nothing; a leading `\` makes a `#` or `!` literal; trailing spaces
  are dropped unless escaped with `\`; `!` re-includes what an earlier pattern excluded;
- a pattern holding a `/` before its end is anchored to the folder its file belongs to; one without matches a name at
  any depth below it; a trailing `/` matches folders only;
- `*`, `?` and `[...]` never match `/`; a leading `**/`, a trailing `/**` and a `/**/` inside match any number of
  folders; other `**` is `*`;
- the last pattern that matches a path decides it; a path under a folder that is excluded stays excluded, whatever a
  later `!` pattern says of the path itself;
- bytes are compared exactly, case included (no `core.ignoreCase`: no configuration is read); a pattern that is not
  UTF-8 is matched as bytes.

- **83. `folder_ignored_files(dir) -> Vec<PathBuf>`.** The files under `dir` that `dir`'s own `.gitignore` files keep
  out, for a folder whose rules are its own, such as an outside folder holding a jj workspace that is not colocated.
  Only the `.gitignore` files in `dir` and its sub-folders are read, each applying to its own folder and below, as
  git applies them; no parent folder's rules, no `info/exclude`, no `core.excludesFile` and no index are read, so a
  `dir` inside another repository is answered with its own rules alone, and a file an index tracks is listed if the
  rules match it. Each ignored file is listed relative to `dir`, sorted by bytes; a file inside an ignored
  folder is listed (git still reads the folder), unless it is in a nested repository (below). A link is listed as a
  file and never followed. An entry named `.git` is skipped, and a sub-folder holding a `.git` entry is not entered,
  inside an ignored folder too: it is another repository, and its files are its own, so none of them is listed. An
  entry named `.jj` is skipped too, at any depth, whatever its rules say, so a jj workspace's store is never walked
  (v0.6.5, Jin #26490). The answer differs from git's listing in two places only: every path under a `.jj` folder is
  left out, and so is the folder entry git 2.56 gives for a nested repository inside an ignored folder (`build/sub/`,
  a folder, where this answer lists none of its files). `dir` itself
  may hold a `.git`; its `.gitignore` files are still the only rules read. An empty folder lists nothing. A
  `.gitignore` or folder that cannot be read is `Failed` naming it; `dir` missing or not a folder is `Failed`.
  Tests (ZITs): each answer equal to
  `git --git-dir=<new repo> --work-tree=<dir> ls-files -o -i -z --exclude-per-directory=.gitignore` on the same
  folder, run with `GIT_CONFIG_NOSYSTEM=1` and `GIT_CONFIG_GLOBAL=/dev/null`. `<new repo>` is the git dir of a
  repository just made by `git init` elsewhere: an empty folder is refused (git 2.56: `fatal: not a git
  repository`), and the new one adds no rule, as its `info/exclude` holds only comments and the global setting keeps
  `core.excludesFile` out. Cases: a plain pattern, an anchored
  one, a trailing `/`, `**` in each place, `!` re-including a file, `!` failing under an excluded folder, an escaped
  `#` and trailing space, a nested `.gitignore` overriding its parent's, a `dir` inside a repository whose own
  `.gitignore` ignores more (not applied), a jj workspace's `.jj` folder (skipped: equal to git's
  listing with every path under `.jj/` taken out), a sub-folder with a `.git` (not entered), and one inside an
  ignored folder (not entered; equal to git's listing with its folder entry, ending in `/`, taken out).
- **84. `sparse_leaves_out(dir, path: &str) -> bool`.** Whether the sparse patterns of `dir`'s working copy leave
  `path` out: decided by the last pattern that matches `path` itself; when none does, by the last that matches the
  nearest folder above it, and so on up; false when the deciding pattern is a positive one, true when it is a `!`
  one or none matches. `path` is `/`-separated from the working copy's top, which `dir` must be; one ending in `/` is asked as
  a folder, any other as a file. The patterns are `<git dir>/info/sparse-checkout`, the git dir found from `dir`'s
  own `.git` as question 79 finds it (so a linked worktree reads its own file). Cone and no-cone files are read the
  same way, as the shared rules above with the file's folder taken as the working copy's top (so a pattern with
  no `/` before its end, such as `*.txt`, still matches at any depth): a cone file is full patterns of a
  narrower form and gives the cone answer, so `core.sparseCheckoutCone` is not read. The answer is what the file
  says, whether or not sparse checkout is on (the file outlives `git sparse-checkout disable`); a caller that needs
  both asks question 79 too. No file there: false for every path. A `dir` with no `.git` of its own is
  `Failed("no .git of its own")`; a file that cannot be read for another reason is `Failed` naming it. `path` is
  checked as question 80 checks it, a trailing `/` allowed. Tests (ZITs): each answer equal to `git sparse-checkout
  check-rules -z` (given the path, run with `--no-cone` for a no-cone file) on the same copy, path by path: a cone
  copy (a file at the top, a file in a parent of a cone folder, a file in the cone, one outside); a no-cone copy
  with `!` patterns and `**`; a linked worktree with its own patterns; after `disable` (the file's answer); and no
  patterns file (false), asserted alone, since `check-rules` is fatal with no patterns file.

## 17. What Mortar and Jin ask for v0.6.5 (Bob, 2026-12-08, creator #1032)

Asked by Mortar (#26873, #26736, #26828) and Jin (#26490), through Ccvcslib-Orc (#1037). Four changes:
- **Index and file writers are never stopped as stuck** (section 1, rule 7). Test (ZIT): a bounded `read-tree` that
  makes no progress for longer than the stuck limit (held on a blocked input, or with the stuck limit shortened for
  the test) is not stopped; a read that stalls the same way still is; a writer past the total limit is still stopped.
- **85. `sparse_off(dir) -> ()`,** in `VcsWorkingCopies`: makes `dir`'s working copy whole, as `git sparse-checkout
  disable` does on git 2.56: every file the sparse patterns left out is written, no entry stays skip-worktree, and
  sparse checkout is turned off for that working copy; a local edit, a deleted file and an untracked file are kept.
  Whole means both: no entry skip-worktree and sparse checkout off. A copy already whole is left as it is (`Ok`); a
  copy with sparse checkout on and no entry skip-worktree has sparse checkout turned off. A copy with no index file yet, as question 64 leaves one, is filled
  whole (every file of its checked-out revision written and the index set to it, as question 65 does) and then
  turned off. That fill writes through a private index (a temporary file in the working copy's own git dir, given
  as `GIT_INDEX_FILE`, removed on every return) and puts it in place as the index, under `index.lock`, only once
  every file is written; so a run stopped during the fill leaves no index, and the next call takes this path again.
  Calling it again after a run that was stopped finishes the work. No time limit (section 5, rule 3).
  Locks, named by a stopped call (section 11): `<git dir>/index.lock`, `config.lock` in the common dir and
  `config.worktree.lock` in the working copy's own git dir; a stop during the private fill names none, as none is
  held then (a temporary index a killed run leaves is not the index, and the next call does not read it).
  Tests (ZITs): a no-index copy stopped after the fill's `read-tree` (held in a post-index-change hook), then called again (every file written); a cone copy (the left-out files
  written; `is_sparse`, question 79, false after); a no-cone copy; a local edit, a deleted file and an untracked
  file each kept; a copy already whole (unchanged); a copy just made by question 64 (filled whole); a linked
  worktree (only it changes); a second call after the first (no change).
- **Question 65 leaves the index's stat data fresh** (section 5, question 65): after it, with no refresh run first,
  `git diff-files --quiet` exits 0 and `git status --porcelain` lists no tracked file (an untracked file still
  shows as `??`).
- **Question 83 skips `.jj`** (section 16, question 83), with no new parameter, so its signature stays.

## 18. What Tessera asks for its watcher (v0.6.8; Bob, 2026-12-08, creator #1192)

Asked by Ting for Tessera's Done 9 (tessera #27608), through Ccvcslib-Orc (#1194). A new method in `VcsReads`
(section 12), so no signature changes and no caller breaks. It runs no git: it reads files only, as section 16's
questions do, so it takes no slot (section 6), section 1's rules 6, 7 and 9 do not apply, and under `GitVcs::under`
(section 11) a deadline of zero or a handle already cancelled answers its `Stop` before anything is read.

- **86. `head_watch_paths(dir) -> Vec<PathBuf>`.** The paths to watch so that any move of HEAD, for the working
  copy whose top is `dir`, changes one of them: HEAD pointing elsewhere, or the branch it names getting a new
  commit. Every path given exists when it is read. A path that changes does not always mean HEAD moved (packed-refs
  changes when any ref is packed or deleted); the caller reads HEAD again to know. After any change the caller asks
  again, since the paths can change (a new loose ref, a new folder for it).
  - **Where the files are.** `dir`'s `.git` is read as question 82 reads it. `Folder`: the working copy's own git
    dir and the common dir are both `dir/.git`. `Linked`: the own git dir is `admin`, and the common dir is `common`,
    or `admin` itself when `common` is `None` (a `.git` file of a separate git dir has no `commondir`). `Absent` is
    `Failed("no .git of its own")`; `Unknown` is `Failed` naming `dir/.git`.
  - **Files backend** (the common dir's `config` sets no `extensions.refStorage`, or sets it to `files`, or does not
    exist; read from the `[extensions]` section as question 79 reads `objectFormat`; a `config` that is not UTF-8 is
    `Failed` naming it). The answer is, in this order:
    1. `<own git dir>/HEAD`. It must exist and its first line, trailing whitespace dropped, must be either `ref:`,
       any run of spaces, tabs, CRs and LFs (none included, as git 2.56 reads it), and a full ref name, or a full
       id (detached). The ref name must start with `refs/`, have no empty, `.` or `..` part, so the file it names
       stays under its git dir, and hold no NUL, CR or LF, which no file name git writes for a ref holds. Anything else is `Failed` naming the file.
    2. Detached: nothing more.
    3. A ref: the ref's loose file, in the own git dir when the name starts with `refs/worktree/`, `refs/bisect/` or
       `refs/rewritten/` (git keeps those per working copy), in the common dir for every other name. If the file
       exists (the entry itself, links not followed, so a dangling link counts), it is given. If it does not (an unborn branch, or a branch held only in packed-refs), the nearest
       folder above it that exists is given instead, since the branch's next commit creates the file there and
       leaves packed-refs as it was (checked on git 2.56: after `pack-refs --all`, a commit wrote
       `refs/heads/master` and packed-refs kept its bytes). The ref's file is read only to tell it exists: a ref
       that is itself symbolic is not followed further, so only HEAD's own target is watched.
    4. `<common dir>/packed-refs`, if it exists.
  - **Reftable backend** (`extensions.refStorage` is `reftable`). HEAD is a fixed stub there and every ref update
    rewrites a stack's `tables.list`, so the answer is `<own git dir>/reftable/tables.list`, then, for a `Linked`
    copy, `<common dir>/reftable/tables.list` (checked on git 2.56: a linked worktree has its own
    `worktrees/<id>/reftable/` stack, which holds its HEAD). A missing `tables.list` is `Failed` naming it.
    Any other `refStorage` value is `Failed` naming it.
  - No path is given twice. Paths are as question 82 gives them (joined to `dir`, not made canonical).

  Tests (ZITs), each asserting the exact list: a branch HEAD with a loose ref and no packed-refs; the same after
  `pack-refs --all` (the `refs/heads` folder and packed-refs), then a commit (the loose file and packed-refs); a
  reftable repository and a linked worktree of one. The other layouts (a branch held only in packed-refs, unborn,
  detached, a linked worktree, a symbolic target, a separate git dir, no `.git`, a HEAD of other text) are the
  crate's mapping, proven on the stand-in (section 38, rule 5). One test watches each answer's paths across the move it covers (a
  commit, a `switch`, a `checkout --detach`) and asserts one of them changed.

## 19. Ref writes with no time limit (v0.6.9; Bob, 2026-12-09, creator #1262)

Asked by Orc-Wuji for Wuji 0.9.3, through Ccvcslib-Orc (#1263). Questions 52 and 53 run their git with no time limit
(section 1, rule 7; section 5, rule 3). No signature changes. The crate runs no other git that writes refs with a
limit: the network writes (68, 69) and the working-copy writes are unlimited already, and the crate never runs
`branch`, `tag` or `pack-refs`. A ref that some other write moves as part of its own work (question 74's commit)
follows that write's limit.

Tests (ZITs), each in a repository whose `reference-transaction` hook sleeps longer than the stuck limit (10 s, or
the stuck limit shortened for the test) and writes nothing to its output:
- question 52 moves its refs (`Moved`), and no `.lock` is left under the git dir;
- question 53 points HEAD at the branch, and no `HEAD.lock` is left;
- with a deadline shorter than the hook's sleep (section 11), question 52 answers `Stopped`, and the ref is where it
  was or where it was asked to go, never half moved; any lock left is named in `locks_left`.

## 20. What Jin asks for file kinds (v0.6.10; Bob, 2026-12-09, creator #1289)

Asked by Orc-Jin (#27754, #27755), through Ccvcslib-Orc (#1290). Jin's key takes each file's kind as `git add` would
record it from that folder, so it needs the two settings git reads for that, as git reads them: every configuration
file, includes, and the platform's defaults. Reading the repository's own config files would miss a global or system
`core.fileMode=false` or an include, and give a kind `git add` does not record. So this question runs git.

- **87. `file_kind_settings(dir) -> FileKindSettings`,** in `VcsReads`. `FileKindSettings { file_mode: bool,
  symlinks: bool }`: the values of `core.fileMode` and `core.symlinks` that git uses in `dir`, as `git add` there
  reads them. One bounded read (section 1, rules 6, 7 and 9 apply as to any read), run in `dir`:
  `git config -z --type=bool --get-regexp ^core\.(filemode|symlinks)$`. It reads the configuration git would read
  there: system, global, the repository's, its worktree config where `extensions.worktreeConfig` is on, and includes.
  `GIT_CONFIG_PARAMETERS` and `GIT_CONFIG_COUNT` are removed, as from every git the crate runs, so the answer is what
  any git the crate runs there reads. Each record is a lower-case key, a newline, and `true` or `false`; where a key appears more
  than once, the last record decides. A key with no record gets git's default: `file_mode` true; `symlinks` true,
  except false on Windows, as Git for Windows defaults. Exit 1 (no key matched) is that default for both, not
  `Failed`. A value git cannot read as a boolean is git's exit 128, `Failed` with git's words. A record the
  crate cannot read (not that shape, or another key) is `Failed` naming the record; git prints none for this
  pattern, so this guards only against a git that changes its output. A `dir` inside a
  submodule or a nested repository answers for that repository, since git finds it from `dir`. A `dir` in no
  repository answers what git would use there (system, global, defaults), `Ok`.

  Tests (ZITs), each answer checked against what `git add` records from `dir` (an executable file staged as 100644
  when `file_mode` is false; a plain file holding a link's target, added over a 120000 entry, staged as 120000 when
  `symlinks` is false and as 100644 when true; a real link is staged 120000 whatever `symlinks` says, checked on git
  2.56, so it shows nothing): nothing set
  (defaults); local `core.fileMode=false`; local `core.symlinks=off` (a value written other than `true`/`false`);
  a global file (through `GIT_CONFIG_GLOBAL`) that sets `core.fileMode=false`, with nothing local; a local `true`
  over a global `false`; an `include.path` file that sets one; a linked worktree whose `config.worktree` overrides
  the repository's; a submodule whose own config differs from its parent's (the submodule's folder gets its own
  answer); `core.fileMode=maybe` (`Failed`).

- **Question 21 is unchanged.** Its bytes are pinned against configuration, file modes included, because Tensile's
  runners compare them across machines; making them follow each repository's settings would change what every
  existing caller gets. For a path inside a submodule or a nested repository, the caller asks with that repository's
  folder as `dir`: question 87 then gives that repository's settings, and question 21 its own diff. A diff that
  takes the repository's own `core.fileMode` is question 88 (section 21), beside 21.

## 21. The tracked diff as the repository stores it (v0.6.11; Bob, 2026-12-09, creator #1321)

Asked by Orc-Jin (#27796) and Designer-Jin (#7395), through Ccvcslib-Orc (#1322). Question 21 pins
`core.fileMode=true`, so a chmod shows as a change even where the repository's own configuration turned file modes
off. Tensile's runners rely on that, so question 21 stays as it is. Jin's key takes a change as `git add` would
store it from that repository, so it gets its own question beside 21.

- **88. `uncommitted_diff_as_stored(dir) -> Vec<u8>`,** in `VcsReads`. Question 21's answer in every respect (its base,
  its flags, its runs, its limits, a folder that is no repository `Failed`), except that `core.fileMode` is not
  pinned. Before 0.7.0 there was a second difference: question 88 read what is stored (section 1, rule 9) where
  question 21 kept its view of replace refs and grafts; since 0.7.0 question 21 reads what is stored too (section
  24). As to `core.fileMode`: the value git uses in `dir` decides, as question 87 reads it, so where it is false a change of the
  executable bit alone is no change. `core.symlinks` is pinned by neither question, so in both the value git uses in
  `dir` decides. The caller asks with a nested repository's own folder as `dir` to get that repository's settings.
  Tests (ZITs): a repository with `core.fileMode=false` and a chmod alone (question 21 shows the mode change; 88 is
  empty); the same with a content change too (88 shows the content change with no mode lines); `core.fileMode=false`
  set only in a global file (through `GIT_CONFIG_GLOBAL`), same answers; `core.fileMode=true` (88's bytes equal 21's);
  a nested repository whose own `core.fileMode` is false inside a parent whose is true, asked with the nested
  folder (88 empty after a chmod there).

## 22. The folders a folder's own `.gitignore` files keep out (v0.6.12; Bob, 2026-12-09, creator #1360)

Asked by Orc-Jin (#27863, rnuxsxyy#5), through Ccvcslib-Orc (#1361). Jin's spec counts a checkout or a git store
under a folder that an outside jj workspace ignores as nothing, judged by that workspace's own `.gitignore` files.
Question 83 lists files only and never enters a sub-folder holding `.git`, so it cannot say that such a folder is
ignored. `is_ignored` and `ignored_folders` run git, which climbs to an enclosing repository and reads
its excludes; other tools rely on that view, so they stay as they are. A new question beside 83 answers folders.

- **89. `folder_ignored_folders(dir) -> Vec<PathBuf>`,** in `VcsReads`. The folders under `dir` that `dir`'s own
  `.gitignore` files keep out, each the topmost such folder: a folder whose own path a pattern keeps out (section
  16's rules, a trailing `/` pattern included), and none of whose parents below `dir` is kept out. Listed relative to
  `dir`, sorted by bytes. It reads what question 83 reads, matches as question 83 matches (the shared rules of section
  16), runs no git, and is stopped as question 83 is. The walk:
  - a folder kept out is listed and not entered, since nothing under it can be let back in;
  - a sub-folder holding a `.git` entry (a folder or a file) is judged as any folder: listed if kept out. It is never
    entered, kept out or not, as it is another repository;
  - an entry named `.git` or `.jj` is skipped at any depth, as in question 83;
  - a link is not a folder: it is never followed and never listed here (question 83 lists it as a file);
  - `dir` itself is never listed. `dir` missing or not a folder, or a `.gitignore` or folder that cannot be read, is
    `Failed` naming it.

  A folder whose every file is kept out by file patterns is not listed unless a pattern keeps out the folder itself:
  its files are question 83's answer. Git's `ls-files --directory` lists such a folder too; this question does not.

  Tests (ZITs): each listed folder, and every folder the walk reaches that is not listed, checked against
  `git --git-dir=<new repo> --work-tree=<dir> check-ignore --no-index -z --stdin` given the folder's path, run as
  question 83's oracle is (a repository just made by `git init` elsewhere, `GIT_CONFIG_NOSYSTEM=1`,
  `GIT_CONFIG_GLOBAL=/dev/null`): listed folders are ignored there and their parents are not; unlisted ones are not
  ignored. Cases: a `build/` pattern; a pattern with no trailing `/` matching a folder; an anchored folder pattern; a
  folder kept out with `!` re-including a folder under it (still kept out: only the top is listed); an ignored nested
  repository made by `git init` (listed, not entered); a nested repository not ignored, with a pattern that matches a
  folder inside it (not entered, nothing under it listed); a linked worktree's `.git` file in a sub-folder (judged as a
  nested repository); a `.jj` folder (skipped); a link to a folder matching a folder pattern (not listed); a folder
  whose files alone are ignored by `*.o` (not listed).

## 23. Every git that writes an index is never taken as stuck (v0.6.13; Bob, 2026-12-09, creator #1433)

Asked by Orc-Wuji, through Ccvcslib-Orc (#1434). Under load, `ccwuji save` saw question 57's `add` quiet for 8 to 12 s,
mostly in system time, and stopped as stuck, as `read-tree` was in v0.6.5. Section 1, rule 7 now names every index
writer the crate runs and covers any it comes to run. No signature changes.

- Question 57's `add` runs never taken as stuck (`GitLimit::BoundedWrite`; since v1.0.2, section 31, with no time
  limit at all), as its `read-tree`, `update-index` and
  `write-tree` already do. It was the one index writer still run plain bounded.
- The other index writers (questions 24, 29 and 30's `add` and `commit`, the working-copy writes' `checkout-index`,
  `restore`, `checkout` and `sparse-checkout`) already run with no time limit, and keep it. Moving them to
  `BoundedWrite` would add a total limit, and a kill at that limit would leave `index.lock` behind (section 19's reason).

Tests (ZITs): question 57 with its `add` making no progress for longer than the stuck limit (held on a blocked input,
or with the stuck limit shortened for the test) is not stopped and answers its tree; past the total limit it was still
stopped, and no `.lock` is left under its private index's folder.

## 24. Rules 6 and 9 for questions 1 to 30, and the git 2.46.0 floor checked (v0.7.0; Bob, 2026-12-09, creator #1470)

Bob's rulings on the designer's review list (creator #1470). No signature changes.

- **Rule 9 for questions 1 to 30.** Every question from 1 to 30 now runs git with `GIT_NO_REPLACE_OBJECTS=1`,
  `GIT_GRAFT_FILE=/dev/null` and `GIT_ADVICE=0`. Before, only questions 1, 2 and 14 did. Questions 51 and 74's hook
  runs are still the exceptions. An answer changes only in a repository that holds a replace ref
  (`refs/replace/`) or a graft file: there, ids, parents, trees, diffs and contents are the stored ones, where
  before they were the replacement's. In every other repository the bytes are the same. The tools that ask
  questions 1 to 30 (Tensile, Tao, Jin and Wuji) are told which of their questions this reaches when the tag is
  made.
- **Rule 6 for questions 1 to 30.** The rule's text now names them. Questions 3, 18, 21 and 28 were brought in line
  earlier as bug fixes. Any read from 1 to 30 still running without `GIT_OPTIONAL_LOCKS=0` and
  `-c diff.autoRefreshIndex=false` is brought in line.
- **The floor, run.** On a real git 2.46.0 build: `GIT_ADVICE=0` silences the graft-file hint (ADR 0019), and
  question 62's `read-tree --no-sparse-checkout` dry run works as on 2.56. If either fails, the floor is raised to
  the first version where both work, and the floor's text says so.

Tests (ZITs): for every question from 1 to 30 that reads history, a repository with a replace ref: the answer is
the stored history's. A graft changes only a commit's parents, so a graft case is written only for the questions that
walk parents: 1 (a name such as `HEAD~1`), 2 and 9. Question 2's diffs on its private index copy keep git's refresh
(rule 6), and its existing tests of a file touched with no change still pass. Questions 51 and 74's hook runs still see the replacement. A read from
1 to 30 leaves the index's bytes and modification time unchanged. On git 2.46.0 (where the test machine has it;
otherwise skipped, naming the missing build): the two floor checks above. Each floor run is also recorded in the
README's status.

## 25. A failure names the git it ran and the signal that ended it (v0.7.0; Bob, 2026-12-09, creator #1478)

Asked by Orc-Wuji (#28582, item 3), through Ccvcslib-Orc (#1479). Before v0.7.0 a git killed from outside the crate
(the OOM killer, a `kill`, another watchdog) already answers `Failed`, with `exit_status: None` and git's stderr as
the message. Nothing in it says which git ran or that a signal ended it, so Wuji cannot say either. This section
adds both. A git ended by an outside signal answers `Failed` in every question, a push (question 69) included even
when it printed every record before the signal: a killed push is not known to be complete.

- **Which error.** A git that started and was ended by a signal the crate did not send answers `Failed`, as before,
  now with `signal: Some(n)` and `exit_status: None`. `Unavailable` keeps two cases only: no git found on an absolute
  `PATH` entry (since v0.7.3; a git found that the system will not start is `Failed`, section 29), and the
  crate's own stop at its stuck or total limit (section 1, rule 7). A stop for a caller's deadline or cancel handle
  stays `Stopped` (section 11). A git that started but whose output cannot be read (a read of its stdout or stderr
  fails, or the thread reading it fails or panics) answers `Failed` (since v0.7.3), with the read error's words
  naming the stream, git's args, and `os_error: None`: `os_error` is set only when git could not be started
  (section 29). The crate tells its own signals apart from an outside one by whether it sent one to
  that git.
- **`VcsFailure`** becomes `#[non_exhaustive]`, with these public fields, each readable:
  - `message: String` and `exit_status: Option<i32>`, as now;
  - `args: Vec<String>`: the arguments git ran with after the program name, in order, exactly as the crate passed
    them, its own `-c` settings included. They are empty where no git ran (a request the crate refused before running
    anything, or an answer it could not use from a run it does not name), except a start that failed, which carries
    the arguments it tried (section 29). An argument that holds a URL with a user
    part (`scheme://user[:password]@host...`) has that part replaced by `***` (`scheme://***@host...`). Each URL
    in the argument is masked on its own: the part masked runs from just after a `://` to the last `@` before the
    next `://` or the argument's end, so two URLs in one argument get two masks and neither host is lost, and a password holding an unencoded `/`, `?`
    or `#` is masked whole, though git's reading (RFC 3986) ends the authority at the first of them. Masking more than
    the user part (where a path holds an `@`) is accepted; showing any of a password is not, with one limit: a password that itself holds `://` is masked
    only after its last `://`, since no rule tells it apart from two URLs in one argument (as `-c
    url.<a>.insteadOf=<b>` gives); such a password is kept whole when written encoded (`%3A%2F%2F`). No
    environment value and no input given to git on stdin is ever included;
  - `signal: Option<i32>`: on macOS and Linux, the signal number that ended git when a signal did and the crate did
    not send it; always `None` on Windows, where a killed process has an exit code (kept in `exit_status`);
  - `os_error: Option<i32>` (v0.7.3): the OS error number when git could not be started, `None` otherwise
    (section 29).
  `VcsFailure::new(message, exit_status)` builds one with no args, no signal and no `os_error`, for callers and tests
  that make one.
  Its `Display` gives the message, then, when a signal is set, `git <args> was stopped by signal <n>`, with `; `
  between the two when the message is not empty.
  `message` is masked by the same rule as `args`: each URL in it, git's own words included, has its user part
  replaced by `***`, since git (RFC 3986) ends the user part at the first `/`, `?` or `#` and so prints the rest of
  such a password in its errors. No secret reaches a failure in any field, except as the one limit above allows
  (a password holding `://`).
- **Paths in args.** The args hold the repository's paths, ref names, commit messages and pathspecs as given. They
  are a caller's data, given back to the caller. They are never sent anywhere by the crate; whether they are logged is
  the caller's decision.

Tests (ZITs, macOS and Linux): a git killed with `SIGKILL` from outside while a read runs (a `cat-file --batch` held
on its input) answers `Failed` with `signal: Some(9)`, `exit_status: None` and its args. A git the crate stops at its
stuck limit still answers `Unavailable`. A refused request (an id that is not hex) has empty args. A remote URL with
`user:secret@` shows `***@` in args and nowhere `secret`. A git exiting 128 has `exit_status: Some(128)`, its args, and
`signal: None`. ZUT: `VcsFailure::new` gives empty args and no signal. `Display` names the signal when set.

## 26. A folder that does not exist is not a working copy (v0.7.2; Bob, 2026-12-10, creator #1648)

Found by the Backporter writing the newcomer docs (#1660), through Ccvcslib-Orc (#1662). Before v0.7.2, a `dir`
that does not exist cannot be the folder git starts in, so the start fails and the question answers `Unavailable`:
the same answer as no git on `PATH`. A newcomer who mistypes a path is told git is missing. Bob's rule for the
newcomer docs (creator #1648) is to fix the code where it does not do what a newcomer needs, never to soften the doc.

- **The answer.** Where a question would start git in `dir`, and `dir` does not exist or is not a folder (a file, a
  link to nothing), it answers `VcsError::NotAWorkingCopy` and starts no git. It is the variant the questions
  already answer for a folder that exists outside any repository: in both cases there is no working copy at `dir`.
  Git says so in one of two ways, matched without regard to case, and both answer `NotAWorkingCopy` on every OS
  (Ccvcslib-Orc #5608): "not a git repository", and "gitfile does not point to a valid repository" (a `.git` file
  whose target is not a repository, which some gits print instead). `GitVcs::release_tags` is the one exception outside a repository, where it
  stays `Failed` (below). `Unavailable` keeps section 25's two cases: no git on an absolute `PATH` entry, and the
  crate's own stop at its stuck or total limit. A folder git may not enter is a start that fails, `Failed` since
  v0.7.3 (section 29).
- **Which questions.** Every question that runs git in `dir`, reads and writes alike, question 22
  (`make_repository`, whose `dir` must exist) and question 71 (`system_version`) included. Questions 48 and 60 do not
  use `dir` (rule 8) and are unchanged. Questions that read files and run no git in `dir` keep the answers their own
  entries give; where one of them falls back to a git run (question 79), the fallback follows this section.
- **When.** The check is made where git would start, so the checks a question makes before it (a refused argument,
  a call already stopped, section 11) answer as they do now. A folder removed between the check and git's start makes
  the start fail, `Failed` with `os_error` set (section 29); nothing more is promised. Settled while building (Coord-lib #1669, Ccvcslib-Orc
  #1671):
  - With no git on `PATH` and a missing folder together, the folder check comes first: `NotAWorkingCopy`.
  - `can_replay` (question 56's probe) answers about the git program, not about `dir`. A kept answer starts no git,
    so it is given whatever `dir` is. Before a kept answer exists, it looks for git first: no git is `Unavailable`,
    and a missing folder then answers `NotAWorkingCopy`.
  - `GitVcs::release_tags`, a method of `GitVcs` and not on `Vcs`, follows this section: a missing folder answers
    `NotAWorkingCopy`. A folder outside any repository stays `Failed` with git's exit code and first line, since a
    query of `origin` there is a failed remote query.
- **No signature changes.** `VcsError` keeps its four variants. The doc line of `NotAWorkingCopy` says it also means a
  folder that does not exist. A caller that read `Unavailable` as "no git" now reads it more truly; a caller that took
  a missing folder's `Unavailable` as "no working copy" now gets `NotAWorkingCopy`, which it already handles.

A missing path or a file answering `NotAWorkingCopy` before git starts, `GitVcs::release_tags` included, is the
crate's own guard, proven by a ZIT (`ccvcslib-git-run`). Tests (ZITs): `working_copy_root`, `system_version`, a write
(`stage_all`) and `make_repository` in an empty folder outside any repository answer as they do now,
`NotAWorkingCopy` for those that need a repository. A call with no git on `PATH` still answers `Unavailable`.
`GitVcs::release_tags` outside any repository answers `Failed` with exit status 128 and the message `128: fatal:
'origin' does not appear to be a git repository` (tests/vcs/git_vcs_release_tags.rs).

## 27. Commits signed as git's configuration says (v0.7.3; Bob, 2026-12-11, creator #13922)

Asked by Orc-Wuji (#1853, corrected #1857), through Ccvcslib-Orc (#1854, #1856, #1858). In Bob's blind reviews of
the public READMEs, outside reviewers named Wuji's unsigned commits a blocker; Bob's round 3 (creator #13922) makes
signing required for Wuji 0.9.5. Questions 54 and 74 never sign (`--no-gpg-sign`), and `git commit-tree` does not
read `commit.gpgSign` at all: checked on 2.56, with it true, a plain `commit-tree` wrote a commit with no `gpgsig`
header. Two new questions make the same commits and sign them exactly when `git commit` would. Git runs the signer
as part of making the signed commit asked for; the crate never names, finds or runs a signer itself, so it runs no
program but git. The charter's line on programs (`docs/CHARTER.md`, "What it does not do") names only the
system's own hooks as part of the operation asked for; the signer git runs for a signed commit is held the same
way here, and whether the charter names it is Bob's to decide. Questions 54 and 74 are unchanged.

- **90. `commit_tree_signed_if_configured(dir, tree: &Revision, parents: &[Revision], message: &str, author:
  Option<Person>, committer: Option<Person>) -> SignedCommitOutcome`** (`VcsWrites`). Question 54's commit of the
  same arguments, signed when git's configuration says commits are signed. `SignedCommitOutcome` is
  `Committed { commit: Revision, signed: bool }` or `SigningFailed { output: String }`.
  1. **Before anything runs:** question 54's refusals.
  2. **Whether to sign.** One bounded read in `dir`: `git config -z --type=bool --get commit.gpgsign`, run as
     question 87's read is (section 20: every configuration file git reads there, includes and the worktree config,
     with the inherited `GIT_CONFIG_PARAMETERS` and `GIT_CONFIG_COUNT` removed), so it reads what the `commit-tree`
     that follows reads. Exit 1 (not set) is false; otherwise the record, `true` or `false`, decides. A value git
     cannot read as a boolean is git's exit 128 (checked on 2.56: `fatal: bad boolean config value 'maybe' for
     'commit.gpgsign'`): `Failed` with git's words, and nothing is written.
  3. **Not signing:** question 54 as it is, answered `Committed { commit, signed: false }`. Its failures are question
     54's.
  4. **Signing:** first question 54 as it is, so every refusal and every failure of git's own checks (a tree or a
     parent with no object, git's identity not set) answers exactly as question 54's does. That commit is left
     unreferenced: objects only, and git's gc removes it. Then the same `commit-tree`, with the same arguments,
     persons and message, with `-S` in place of `--no-gpg-sign`. A bare `-S` makes git take `user.signingKey` (else
     the committer's identity), `gpg.format` and that format's program as `git commit` does; the crate passes no key
     and no program. Success is `Committed { commit, signed: true }`, with the signed commit's id. A failing exit is
     `SigningFailed { output }`: git's stderr from that run as text, any bytes that are not UTF-8 replaced, which
     holds the signer's own words. Checked on 2.56:
     - an ssh key that needs a passphrase: exit 1, `error: Enter passphrase for "<key>": Load key "<key>": incorrect
       passphrase supplied to decrypt private key?`;
     - `gpg.format` openpgp with no gpg installed: exit 1, `error: cannot run gpg: No such file or directory` and
       `error: gpg failed to sign the data:`;
     - `gpg.format=ssh` with no key set: exit 128, `fatal: either user.signingkey or gpg.ssh.defaultKeyCommand needs
       to be configured`.

     Question 54's run has just passed git's checks on the same input, so a failure here is the signer's. The one
     other cause git reports the same way, failing to write the object (a full disk), is also answered
     `SigningFailed`, with git's words saying so. A git ended by a signal the crate did not send is `Failed`
     (section 25), a stop for a caller's deadline or cancel handle is `Stopped` (section 11), and a stop at the
     limit is `Unavailable` (rule 7).
  5. **No prompt.** The signing run never waits on a person at a terminal. On macOS and Linux it starts in a new
     session (`setsid`), whether or not the call has a deadline or a cancel handle, so neither it nor its signer has
     a controlling terminal, and neither can open `/dev/tty`. A session leader leads its own process group, so for a
     call with a deadline or a cancel handle the new session takes the place of section 11's new process group (a
     process that already leads a group cannot start a session), and section 11 stops that group, the signer
     included. Its stdin is the message. It runs without
     `GPG_TTY`, with `SSH_ASKPASS_REQUIRE=never` (ssh starts no askpass program) and with `GIT_TERMINAL_PROMPT=0`.
     A key that needs a passphrase typed then fails at once. Checked on 2.56 under a pseudo-terminal: without the
     new session, ssh-keygen prompted on the terminal and waited, even with stdin closed; with it, exit 1 at once. A
     key that an agent already holds (`SSH_AUTH_SOCK`, or gpg-agent with the passphrase cached) signs with no
     prompt, as it does for `git commit` (checked: a passphrase key added to ssh-agent signed, verdict `G`). What
     gpg-agent shows on its own (a graphical pinentry), and a hardware key waiting for a touch, are the user's own
     setup: the run waits for them up to the total limit. On Windows there is no controlling terminal to drop: the
     signing run starts with no console window (`CREATE_NO_WINDOW`, set with std's `creation_flags` under
     `cfg(windows)`), so a prompt can be neither seen nor answered, and a signer that waits for one is stopped at the
     total limit. The flag is the signing run's only: no other git the crate runs gets it.
  6. **Limits and the cap.** Step 2's read is bounded (rule 7). Question 54's run is bounded, as question 54's is.
     The signing run is bounded and never taken as stuck (`GitLimit::BoundedWrite`, rule 7): a signer waiting on an
     agent, a pinentry or a touch shows neither a running thread nor cpu growth, so only the total limit (60 s)
     applies. At that limit the whole group is stopped, the signer included, for a call with neither a deadline nor
     a cancel handle too: on macOS and Linux the session's process group as section 11 stops a group (`SIGTERM`,
     then killed one second later); on Windows the signing run is in a job object of its own whatever the call,
     and the job is ended. The answer is `Unavailable` (rule 7). This is the one exception to rule 7's "git itself,
     killed" and to section 11's unarmed git that "starts as it always has": a signer left running after the
     answer would keep its prompt open, or its key busy, with nobody waiting for it.
     - **Under a hook.** Asked from inside a hook (an inherited slot token, section 6), the signing run still starts
       a session of its own (step 5), so it leaves the parent git's group and the parent's stop does not reach it;
       only its own call's stop or its own total limit stops it, and a failed wait (section 6, item 1) or a failed
       read of its output (section 25) stops its own session's group, never the parent's. This is the one
       exception to section 11's rule that a git under a hook
       stays in its parent's group: keeping it there would give the signer the hook's terminal. Its other runs
       (step 2's read, question 54's run) stay in the parent's group as section 11 says.
     - **A pipe held after git exits.** A signer that keeps git's stdout or stderr open after git itself has exited
       does not hold the answer past the total limit: the readers of those pipes are bounded by the same limit,
       and when it passes the session's group (or the job) is stopped and the answer is `Unavailable`, for a call
       with neither a deadline nor a cancel handle too. Section 11's "a reader left waiting on a pipe ... is left to
       end on its own" does not apply to the signing run. A reader that fails (section 25) stops that group too
       before the answer, whatever the call.
     - **A failed wait.** When the system will not report the signing run's exit (section 6, item 1), its group
       (the session, or on Windows the job) is stopped before its slot is freed, for a call with neither a deadline
       nor a cancel handle too, and the answer is `Failed`.
     Every run takes a slot (section 6). For a call with neither a deadline nor a cancel handle the signing run's
     slot is freed at git's wait, as section 6, item 1 says for every unarmed run; the session's group is still
     stopped at the total limit if a signer holds git's pipes, and that signer is not a git, so the cap holds.
  - **Floor.** `commit-tree -S`, and ssh signing (git 2.34), are older than the write floor (2.46.0, section 7).
- **91. `commit_with_hooks_signed_if_configured(dir, tree: &Revision, parents: &[Revision], message: &str, author:
  Option<Person>, committer: Option<Person>) -> SignedHookedCommit`** (`VcsHooks`). Question 74 in every step and
  every rule, except two. Question 90's step 2 (whether to sign) runs after question 74's step 1 and before the
  private index is set, so a value git cannot read fails before any hook runs. And step 6's `commit-tree` is question
  90's steps 3 and 4. `SignedHookedCommit` is `Committed { commit: Revision, message: String, signed: bool }`,
  `Refused { hook: CommitHook, exit: i32, output: String }` (question 74's), or `SigningFailed { output: String }`
  (question 90's). After a refusal no signing run starts. After `SigningFailed` no signed commit exists; the unsigned
  commit question 54's run wrote is left unreferenced, as in question 90, and the hooks have run.
- **Question 30 is unchanged.** `commit_index`, Tao's baseline commit, keeps `-c commit.gpgsign=false`. Wuji does not
  call it: Orc-Wuji's ask (#1853) cited its `git_commit_index.rs:64` for question 74, whose commit is question 54's
  `commit-tree` (section 9, step 6), and Wuji's code calls questions 54 and 74 only.

Tests (ZITs). The ssh signing rows run where `ssh-keygen` is on `PATH`, as question 78's do:
- `commit.gpgSign` not set: `Committed { signed: false }`, with the id question 54 gives for the same arguments
  (both persons dated) and no `gpgsig` header.
- Set true locally, with `gpg.format=ssh` and a key with no passphrase: `signed: true`, and question 78 with an
  allowed-signers file answers `Good` with that key.
- True only in a global file (`GIT_CONFIG_GLOBAL`): signed. A local `false` over a global `true`: not signed. `yes`,
  a boolean git reads: signed.
- `commit.gpgSign=maybe`: `Failed` with git's words, and no commit object written.
- A tree with no object, with signing on: `Failed` as question 54 answers it, not `SigningFailed`.
- `gpg.format=ssh` with neither `user.signingKey` nor `gpg.ssh.defaultKeyCommand`: `SigningFailed`, its output naming
  `user.signingkey`.
- A key with a passphrase, on macOS and Linux, asked from a child test process that holds a pseudo-terminal as its
  controlling terminal, so a signer could prompt there: `SigningFailed` with ssh-keygen's words. A run that waited on
  the terminal would instead be stopped at the total limit and answer `Unavailable`.
- Question 91: hooks pass with signing on gives a signed commit of the tree pre-commit left and the message
  commit-msg left. A refusing pre-commit with signing on gives `Refused`, and no signing run starts. A signer that
  fails gives `SigningFailed`. `commit.gpgSign=maybe` gives `Failed`, with no hook run.

## 28. A configuration key's value, with its scope and file (v0.7.3; Bob, 2026-12-11, creator #13922)

Asked by Orc-Wuji (#1782, #1785), through Ccvcslib-Orc (#1792). Bob's round 3 (creator #13922) makes Wuji's shared
`core.hooksPath` refusal required for 0.9.5. Wuji's guard (its ADR 0086) refuses to install its hooks into a
`core.hooksPath` set at any scope but local or worktree, since hooks there would run in every repository that shares
the folder. Its refusal names the scope and the file, so the user fixes the setting in the right place. Question 47
(`hooks_folder`) answers where the hooks are, not where the setting came from.

- **92. `config_origin(dir, key: &str) -> Option<ConfigSetting>`** (`VcsReads`). The value git uses for `key` in
  `dir`, with the scope and the file it came from. `ConfigSetting { value: String, scope: ConfigScope, origin:
  PathBuf }`; `ConfigScope` is `System`, `Global`, `Local` or `Worktree`. `None` when no file sets `key`.
  - **The run.** One bounded read in `dir`: `git config --show-scope --show-origin -z --get <key>`, and a second
    only when the origin it prints is relative (below). The first reads what any
    git the crate runs there reads (section 20: every file, includes and the worktree config, with
    `GIT_CONFIG_PARAMETERS` and `GIT_CONFIG_COUNT` removed). It runs without the crate's own `-c
    diff.autoRefreshIndex=false` (section 1, rule 6): `git config` reads no index, so the setting protects nothing
    there, and with it a question for that key would answer the crate's own setting. The rest of rules 6, 7 and 9
    apply.
  - **Refused before git runs:** a `key` that starts with `-`, or holds a NUL or a line break (LF or CR), is
    `Failed("not a config key")`.
  - **The answer.** Exit 0 prints one record: the scope, a NUL, the origin, a NUL, the value, a NUL.
    - Where `key` is set more than once, git prints the last, which is the one git uses (checked on 2.56).
    - An included file is named itself, and takes the scope of the file that includes it (checked: an
      `include.path` in the repository's config gave `local` and the included file).
    - `value` is the value as written, an empty value as `""`, a line break kept; it is not read as a boolean, a path
      or anything else. A key written with no `=` (git's bare form, which git reads as boolean true) prints the
      same record as an explicit empty value (checked on 2.54, `core.sparseCheckout` both ways: identical bytes), so
      both answer `""` and this question cannot tell them apart (Ting #43587, creator #6147). A caller that wants a
      boolean asks the question that owns it (79 `is_sparse`, 97's `cone`), not this one.
    - `origin` is the path after git's `file:`, always absolute. Where git prints it relative, it is joined to the
      folder git worked in: the top of `dir`'s working copy when `dir` is inside a working tree (git printed
      `.git/config` from a subfolder), else `dir` (git printed `config` at the top of a bare repository and inside a
      `.git` folder, and for a relative `GIT_CONFIG_GLOBAL` or `GIT_CONFIG_SYSTEM`). That top comes from a second
      bounded read in `dir`, run only for a relative origin: `git rev-parse --show-toplevel`, under the same rules
      as the first, without the crate's own `-c` too. Its line is the top. Two of its exits mean there is no working
      tree, and the origin is joined to `dir` made absolute: exit 128 with `fatal: this operation must be run in a
      work tree` (checked on 2.56, inside a `.git` folder and at the top of a bare repository), and exit 128 with
      either of section 26's no-repository wordings, `not a git repository` or `gitfile does not point to a valid
      repository` (a `dir` in no repository, where only a relative `GIT_CONFIG_GLOBAL` or
      `GIT_CONFIG_SYSTEM` prints a relative origin). Any other failure of it is `Failed` with git's words. Checked
      on 2.56 that the joined path is the file git read: with `GIT_CONFIG_GLOBAL=g.cfg`, asked from a subfolder of a
      working copy, git read the top's `g.cfg`, not the subfolder's; outside any repository, `dir`'s. Git printed the absolute path for the repository's config read from a linked worktree or from
      a folder inside a bare repository, and for the system and global files.
  - **Not set, and failures.** Exit 1 with nothing on stderr is `None`. Exit 1 with stderr (git refused the key:
    checked, `error: key does not contain a section: nodot`), and every other failing exit, is `Failed` with git's
    words. Git before 2.26 has no `--show-scope`; its refusal is `Failed` with git's words, since reads keep no floor
    (section 1, rule 6). A record the crate cannot read is `Failed` naming the record: not three fields, an origin
    that is not `file:`, a scope other than the four, or a value or path that is not UTF-8. With no `-c` and no
    `GIT_CONFIG_PARAMETERS`, git prints no `command` scope and no `command line:` origin.
  - A `dir` outside any repository answers from the system and global files, `Ok`, as question 87 does. A `dir` that
    does not exist is `NotAWorkingCopy` (section 26).

Tests (ZITs):
- Not set: `None`.
- Set only in a global file (`GIT_CONFIG_GLOBAL`): `Global`, that file.
- Set locally and globally, asked from a subfolder: `Local`, the repository's config as an absolute path.
- An empty value: `""`. Set twice locally: the second value.
- Through an `include.path` in the repository's config: `Local`, the included file.
- In a linked worktree with `extensions.worktreeConfig` on and a value in its `config.worktree`: `Worktree`, that
  file. The repository's own config read from a linked worktree: `Local`, the common config.
- A bare repository, asked at its top: `Local`, its `config` as an absolute path. Asked inside the `.git` folder of a
  working copy: `Local`, that `config` as an absolute path.
- A system file through `GIT_CONFIG_SYSTEM`: `System`, that file.
- A relative `GIT_CONFIG_GLOBAL`, asked in a folder outside any repository: `Global`, joined to that folder. Asked
  from a subfolder of a working copy: `Global`, joined to the top.
- A value holding a line break: whole.
- A key with no section: `Failed` with git's words. A key starting with `-`: `Failed("not a config key")`, with no
  git run.

## 29. A git that cannot be started says why, after two more tries (v0.7.3; Bob, 2026-12-11, creator #1874)

Asked by Orc-Wuji (#1860; creator #13894, Dan #30681), through Ccvcslib-Orc (#1861); creator, for Bob (#1874):
"a spawn that fails is Failed(VcsFailure) with the step, git path and errno text; Unavailable stays for no git
found; plus the two back-off retries on EAGAIN/EMFILE/ENFILE. No 0.8.0." Under load (load 88, launchd's soft
open-files limit of 256), Wuji's need and join got a bare `Unavailable`. Before v0.7.3 the crate answers `Unavailable`
both when no git is found and when the system refuses to start a git it found (too many open files, too many
processes, a folder git may not enter), and keeps no cause, so a caller cannot tell a missing git from a machine out
of file handles.

- **Which error.** Where the crate starts git, three outcomes are now told apart:
  - **No git** on an absolute `PATH` entry (`git_program`): `Unavailable`, as before. With section 1, rule 7's stop at
    the stuck or total limit, these are `Unavailable`'s only two cases.
  - **A call already stopped** (its deadline passed, its handle cancelled) before or while waiting for a slot:
    `Stopped`, as section 11 already answers it.
  - **The start fails** (the system's call to start the process, or to make its pipes, returns an error): `Failed`
    with a `VcsFailure` whose `message` is `git could not be started: <program> in <dir>: <error>` (the program's
    path, the folder git was to start in, and the error as the OS words it, with its number, as Rust gives it:
    `Too many open files (os error 24)`), with ` (tried N times)` added when more than one start was made, `N`
    being the real count (a retry ended by an error that is not retried makes 2). The error named is the last
    start's. Its `args` are the
    arguments the crate tried to start git with, masked as section 25 masks them; `exit_status` and `signal` are
    `None`; and the new field `os_error` holds the error's number.
- **`VcsFailure` gains `os_error: Option<i32>`:** the OS error number when git could not be started (`errno` on every
  system but Windows, the system error code on Windows), `None` in every other failure. `VcsFailure` is `#[non_exhaustive]`
  (section 25), so the field is added with no signature change. `VcsFailure::new` sets it to `None`. `Display` is
  unchanged: the message already holds the error's words.
- **Two more tries.** On every system but Windows (macOS, Linux and the other Unix systems), a start that fails with `EAGAIN` (the process limit, or no memory to fork),
  `EMFILE` (this process's open-file limit) or `ENFILE` (the system's) is tried again after 100 ms, and once more
  after a further 400 ms. Each of these clears when other processes end or close files. Any other error is answered at
  once. Every git the crate starts goes through this one place: questions, hook runs and the signing run of section
  27 alike. The run keeps its slot while it waits, so the cap (section 6) still holds. A call's deadline and cancel
  handle are checked before each try: a stopped call starts no further try and answers `Stopped`. After the third
  failure, or after a retry that fails with an error not retried, the answer is `Failed` as above. Windows retries nothing; its start errors are answered at once.
- **A folder git may not enter** (a folder with no execute permission for the user) is a start that fails, `EACCES`,
  and so is now `Failed`, not `Unavailable` (section 26 named it under `Unavailable`).
- **No signature changes.** `VcsError` keeps its four variants. A caller that read `Unavailable` as "no git" now reads
  it truly. A caller that took a start failure's `Unavailable` as "try later" now gets `Failed` with `os_error` set,
  which says which.

Tests: a ZUT for which errors are tried again and the waits between tries (`EAGAIN`, `EMFILE` and `ENFILE` twice;
`EACCES`, `ENOENT` and any other never; none on Windows), and for the count in the message (none for one start, 2
for a retry ended by `EACCES`, 3 for three). ZITs, on macOS and Linux:
- A child test process with its open-file limit (`RLIMIT_NOFILE`) lowered so that no pipe can be made asks a read:
  `Failed`, `os_error` `EMFILE`, a message starting `git could not be started:` and ending `(tried 3 times)`, the
  read's args, `exit_status` `None`.
- A folder with its permissions removed (skipped when run as root, who may enter it): `Failed`, `os_error` `EACCES`,
  no `(tried 3 times)`.
- With no git on `PATH`: still `Unavailable`.

## 30. Output counts as work, and the replay is never taken as stuck (v1.0.1; creator #2092, required)

Asked by Orc-Dan (#32331) and Orc-Wuji (#14832), through creator (#2092, required) and Ccvcslib-Orc (#2093, #2094).
At load 250 to 290 a healthy git replay or ref move was quiet for longer than the stuck limit (10 s), was stopped as
stuck and answered `Unavailable`: joins of a six-line commit failed three times in a row, and Wuji's publish stopped
halfway. A stop that turns machine load into failures prevents no unrecoverable error.

- **Output counts as work** (section 1, rule 7). Output the crate read from git, on stdout or stderr, since the
  last look keeps a bounded run from being taken as stuck, as a running thread or cpu growth does. Stuck now means
  none of the three. On Windows, where no thread state is read, output counts beside the cpu time.
- **Question 56's `replay` is never taken as stuck** (`GitLimit::BoundedWrite`): only the total limit (60 s) applies
  to it (until v1.0.3, which lifts the total limit too: section 32). Its usage probe (`replay -h`, shared with
  `can_replay`) is a read and keeps the stuck limit.
- **Ref writes are unchanged.** Questions 52 and 53 already run with no time limit (section 19); this section adds
  none. The crate runs no `cherry-pick` and no `rebase`; one it came to run would write an index, and rule 7 covers
  that.
- No signature changes. The total limit and the cap (section 6) are unchanged.

Tests: a ZUT that a run whose output grew since the last look, with no thread running and no cpu growth, is working,
and that a run with none of the three is stuck. A ZIT: question 56 with its `replay` making no progress for longer
than the stuck limit (held on a blocked input, or with the stuck limit shortened for the test) is not stopped and
answers; past the total limit it was still stopped (until v1.0.3, section 32).

## 31. Question 57's add has no time limit (v1.0.2; creator #2112)

Asked by Orc-Ting (#32355), through creator (#2112) and Ccvcslib-Orc (#2113). Written for 1.0.1, which shipped without
it, it comes in 1.0.2 (Ccvcslib-Orc #2145).

- **Question 57's `add --sparse -A` has no time limit** (`GitLimit::Unlimited`): over Ting's large sparse
  `zwt/tools` folder it ran past the total limit (60 s) twice in a day. Section 1, rule 7 lets an index writer run
  with no time limit, and this one writes only the question's private index, removed on every return, so nothing is
  left half-written in the working copy. Only a caller's deadline or cancel handle (section 11) stops it. Its
  `read-tree` and `write-tree` stay bounded and never taken as stuck.
- No signature changes.

Test: question 57's `add` held past the total limit (shortened for the test) is not stopped, and the question
answers its tree.

## 32. Question 56's replay has no time limit (v1.0.3; creator #2216, required)

Asked through creator (#2216, required: joins on Dan, Ting and moot were blocked) and Ccvcslib-Orc (#2218). Under
load 160 to 276 a healthy `replay` of 4 to 6 commits ran past the total limit (60 s), was stopped and answered
`Unavailable`, so the joins failed. Section 30 had already stopped taking it as stuck; its size under load, not a
hang, made it long.

- **Question 56's `replay` has no time limit** (`GitLimit::Unlimited`): it writes only the replayed commits'
  objects and moves no ref (the caller moves them with question 52), so a run stopped at a caller's deadline leaves
  only unreferenced objects, nothing half-done. Only a caller's deadline or cancel handle (section 11) stops it.
  Its usage probe (`replay -h`, shared with `can_replay`) is a read and stays plain bounded.
- No signature changes.

Test: question 56's `replay` held past the total limit (shortened for the test) is not stopped, and the question
answers `Moves`. Section 30's test that the replay is still stopped past the total limit is history and goes.

## 33. Question 32's for-each-ref is never taken as stuck (v1.0.4; creator #2255)

Asked by Orc-Jin (#32744), through creator (#2255) and Ccvcslib-Orc (#2257). Under load 160 to 280 question 32's
`for-each-ref` showed no output, no running thread and no cpu growth for longer than the stuck limit (10 s), was
stopped as stuck and answered `Unavailable`. A git waiting on a busy disk looks like that (section 1, rule 7).

- **Question 32's `for-each-ref` is never taken as stuck** (`GitLimit::BoundedWrite`): only the total limit (60 s)
  applies to it (until v1.0.5, which lifts the total limit too: section 34). It is the first read named in rule 7's
  list; it writes nothing, so a stop at the total limit leaves nothing behind. Other reads keep the stuck limit.
- No signature changes.

Test: question 32 with its `for-each-ref` making no progress for longer than the stuck limit (held on a blocked
input, or with the stuck limit shortened for the test) is not stopped and answers; past the total limit it was
still stopped (until v1.0.5, section 34).

## 34. Question 32's for-each-ref has no time limit (v1.0.5; creator #2298)

Asked by Orc-Jin (#32901), through creator (#2298) and Ccvcslib-Orc (#2299). Over about 20,000 loose refs under
load, question 32's `for-each-ref` was still working at the total limit (60 s), was stopped and answered
`Unavailable` ("moving the old refs ... was stopped: running for 60 s"). Section 33 had already stopped taking it
as stuck; the number of refs under load, not a hang, made it long.

- **Question 32's `for-each-ref` has no time limit** (`GitLimit::Unlimited`), as question 56's `replay` since v1.0.3
  (section 32): neither the stuck limit nor the total limit applies to it. It is a read and writes nothing, so a run
  stopped at a caller's deadline leaves nothing behind. Only a caller's deadline or cancel handle (section 11) stops
  it. The cap on git processes (section 6) still holds: it keeps its slot while it runs.
- Other reads keep the stuck limit and the total limit.
- No signature changes.

Test: question 32 with its `for-each-ref` held past the total limit (shortened for the test) is not stopped, and the
question answers its refs. Section 33's test that it is still stopped past the total limit is history and goes.

## 35. Question 62 refuses an untracked file at a path the move removes (v1.0.6; creator #2323)

Asked by Orc-Wuji (#33526), through creator (#2323) and Ccvcslib-Orc (#2325). Question 62's check also refuses with
`error: Untracked working tree file '<p>' would be removed by merge.` when an untracked file sits at a path the move
removes. The crate read only `... would be overwritten by merge.` and answered an error, not `Refused`.

- **The removed case is a path in the way.** Question 62 answers `Refused` with every path git names in either
  message, and nothing changes. Removing an untracked file would lose work the move does not own, so the crate
  refuses, as it does for a file the move would write over. The move's own run refuses the file as the check does.
- The message is checked on git 2.56 only, not on the 2.46 floor; a git that words it otherwise makes the question
  answer an error, never wrong data.
- No signature changes.

Test: question 62 with an untracked file at a path the move removes answers `Refused` naming that path; the file is
still on disk with its bytes, and the index and files are unchanged.

## 36. Pushes that also answer the remote's messages (v1.1.0; creator #2372)

Asked by Orc-Wuji (#35216; Wuji's publish-hotfix fix, their ADR 0106, then Dan), through creator (#2372) and
Ccvcslib-Orc (#2373). Questions 69 and 69a read only `push --porcelain`'s stdout. What the remote's hooks print, which
git writes to stderr as `remote: ` lines, is dropped, so a `HookDeclined` reaches the caller with no reason. Two new
questions answer those lines beside the outcomes. They are new methods, so 1.1.0 (a new feature); questions 69 and
69a are unchanged, and no signature changes.

- **69b. `push_refs_with_messages(dir, remote: &str, pushes: &[RefPush], label: Option<&OperationLabel>) ->
  PushReport`** (`VcsRemotes`). Question 69 with all its rules: the same run, checks, refusals before git runs,
  outcomes and tracking refs. `PushReport { outcomes: Vec<PushOutcome>, remote_messages: Vec<String> }`, a plain
  struct: `outcomes` is what question 69 answers, and `remote_messages` is what the remote printed (below).
- **69c. `push_refs_atomic_with_messages(dir, remote: &str, pushes: &[RefPush], label: Option<&OperationLabel>) ->
  PushReport`** (`VcsRemotes`). Question 69a with all its rules, answered as 69b.
- **The remote's messages.** Git writes each line the remote sends on its message channel to stderr as `remote: `
  and the line: what the remote's `pre-receive`, `update` and `post-receive` hooks print, on their stdout and stderr
  alike, and the remote's own errors (`remote: error: hook declined to update <ref>`). `remote_messages` holds them
  in order: git's stderr split at each line feed and each carriage return; each part that starts `remote:` kept,
  with `remote:` and the one space after it removed, then a final `ESC [K` if present (git's clear-to-end-of-line,
  which it prints only to a terminal) and the whitespace at its end (git pads each line with spaces, so a hook's own
  trailing spaces go too); an empty line kept as `""`; bytes that are not UTF-8 replaced; and each URL's user part
  masked as section 25 masks a failure's args (`scheme://***@host...`; creator #2382), so no secret reaches a caller.
  Every other stderr line (git's own `error: failed to push some refs to ...`) is left out. Every report carries
  them, a push accepted included (a `post-receive` hook's note). No pushes is an empty report with no run. A push
  that answers `Failed` (a local `pre-push` hook, a remote that ended) carries git's stderr in its failure, as
  today, and no report.
- **One run path.** Question 69 answers 69b's `outcomes`, and 69a answers 69c's: the crate has one push run and
  one reading of its output.
- **A guard in the remote's `reference-transaction` hook is not on the message channel.** Checked on git 2.56,
  against a path and a `file://` URL, atomic or not: a guard refusing in the `preparing` or the `prepared` phase
  made the remote end. Git exited 128 with no porcelain line; stderr held the guard's own words with no `remote: `,
  then `fatal: in 'prepared' phase, update aborted by the reference-transaction hook` and `fatal: the remote end
  hung up unexpectedly`. Questions 69, 69a, 69b and 69c alike answer that `Failed`, the guard's words in its
  message. `[remote rejected] (failed to update ref)` from such a guard (Orc-Wuji #35216) was not seen on 2.56;
  where git prints it, it stays `Refused(Other("failed to update ref"))`, with whatever `remote: ` lines git
  printed in `remote_messages`.

Checked on git 2.56, a bare remote at a path, `push --porcelain`:
- A `pre-receive` hook printing `first line`, an empty line, `with cr` CR `after cr`, `  indented   `, `on stderr`
  (to its stderr) and `no newline at end` (no final line feed), then exiting 1: exit 1, stdout
  `[remote rejected] (pre-receive hook declined)`; stderr `remote: first line` and eight spaces, `remote: ` alone,
  `remote: with cr` and eight spaces then CR, `remote: after cr` and eight spaces, `remote:   indented` and eleven
  spaces, `remote: on stderr` and eight spaces, `remote: no newline at end`, each but the CR one ended by a line
  feed, then `error: failed to push some refs to '<remote>'`. `remote_messages`: `first line`, `""`, `with cr`,
  `after cr`, `  indented`, `on stderr`, `no newline at end`.
- An `update` hook declining one ref of two: that ref `[remote rejected] (hook declined)`, the other pushed, exit 1;
  `remote_messages`: the hook's line, then `error: hook declined to update refs/heads/<ref>`.
- A `post-receive` hook printing `accepted, thanks`, the push accepted, exit 0: `remote_messages`: `accepted,
  thanks`.
- The `reference-transaction` guard: as above.

Tests: those four through 69b; a hook printing `https://u:p@h/r`, answered `https://***@h/r`; 69c with the
`pre-receive` hook declining, every push refused, the same messages; and questions 69 and 69a answering the same
outcomes as 69b and 69c.

## 37. Under the hook policy, git keeps the caller's identity (v1.1.0; creator #2394)

Asked by Wuji (W-identity), through creator (#2394), Ccvcslib-Orc (#2395) and lib (#2397). `GitEnvPolicy` says which
variables a git run removes from the environment it inherits, so git answers about the folder it runs in and not
about a repository, store or config an inherited variable names. `Lifecycle` removes the variables that point git
elsewhere or change how it reads (the repository and store redirects, discovery, injected config, `GIT_CONFIG`,
`GIT_PREFIX` and the four pathspec variables, and since ADR 0105 the history and shallow redirects below). `Hook`,
for a caller running inside a git hook, removes every
`GIT_*` variable but `GIT_EXEC_PATH`, names compared without case. Until 1.1.0 that took the caller's identity too,
so a harness that sets it committed as someone other than git would.

- **`Hook` keeps four more:** `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`, `GIT_COMMITTER_NAME` and
  `GIT_COMMITTER_EMAIL`, compared without case as `Hook` compares every name. They say who writes, not which
  repository git reads, so the policy's purpose holds. Only those four: `GIT_AUTHOR_DATE`, `GIT_COMMITTER_DATE` and
  every other `GIT_*` are still removed, so a date inherited from an outer git run never dates a new commit.
  `Lifecycle` already kept all six.
- **Every run under `Hook` keeps them**, so three answers change where the caller sets them: question 56's
  `replay` writes its commits with that committer; a ref write (52, 53) records that identity in the reflog entry
  git writes; and the hooks questions 74 and 91 run (`pre-commit`, `commit-msg`) see them.
- **A question given a person is unchanged.** A run given a `Person` sets that role's name, email and date, and one
  given `None` removes all three so git takes its configured identity; that run's own setting comes after the
  policy, so neither depends on what the caller inherited.
- `git_env_removed(GitEnvPolicy::Hook, names)` no longer names the four. No signature changes.
- **`Lifecycle` also removes four history and shallow redirects** (Neon defensive review, creator #4514; Ccvcslib-Orc
  #4521; ADR 0105): `GIT_SHALLOW_FILE`, `GIT_SUPER_PREFIX`, `GIT_GRAFT_FILE` and `GIT_REPLACE_REF_BASE`. Each makes git
  read another shallow file, another graft file or another replace-ref namespace, or shifts the paths git is given,
  so each points git elsewhere. That is what `Lifecycle` removes.
  - Section 1, rule 9 already sets `GIT_NO_REPLACE_OBJECTS=1` and `GIT_GRAFT_FILE=/dev/null` on every run but its two
    exceptions: question 51 and question 74's hook runs. The removal matters there. Those runs now see the repository's
    own grafts (`info/grafts`) and replace refs (`refs/replace/`), as plain git in that folder shows them, never a file
    or namespace an inherited variable names.
  - `GIT_SUPER_PREFIX` is no longer read by git 2.54, which passes the prefix as `--super-prefix`. Older git reads it,
    and reads keep no version floor (section 1, rule 6), so it is removed too.
  - `Hook` already removes all four, since it removes every `GIT_*` but the kept ones.

  Tests: a ZUT that `git_env_removed(GitEnvPolicy::Lifecycle, names)` names each of the four, compared as the other
  `Lifecycle` names are (exact on macOS and Linux, without case on Windows). A ZIT on real git: question 51's `LogWithPatches` from the root to a
  commit two above it, run with `GIT_GRAFT_FILE` naming a file that gives that commit no parent, counts what it counts
  with the variable unset.

Tests: under `Hook`, with the four and `GIT_COMMITTER_DATE` set in the caller's environment, question 56 replays
with that committer's name and email and a date of now; a ref write's reflog entry names them; question 54 given
`None` for both roles still commits with git's configured identity. A zut: `git_env_removed` names
`GIT_COMMITTER_DATE` and none of the four, in any case.

## 38. The workspace: seven layer crates (M20; Bob 2026-12-17, creator #2404)

Bob chose (creator #2404) to make ccvcslib a workspace of layer crates under the house design rule (the fleet skill
`house-design`; Bob's test clean-up brief of 2026-12-17), so an edit to one layer runs only that layer's tests, its
contract suite and the end-to-end tests. M20's waves build it; until a wave lands, its files stay where they are.
Callers keep using `ccvcslib` alone: its public paths, types and behaviour do not change.

| Crate | Kind | Holds | May depend on |
|---|---|---|---|
| `ccvcslib-data` | data | the plain values the questions take and answer: `Revision`, the outcomes and refusals, `VcsError`, `VcsFailure`, `Person`, `RefPush`, `CallControl`, `GitEnvPolicy`, ... | nothing local |
| `ccvcslib-text` | pure | functions with no I/O: git output parsers, input checks, masks, globs, path and text helpers | data |
| `ccvcslib-api` | interface | `Vcs` and the five capability traits (section 12) with their blanket impls | data |
| `ccvcslib-run-api` | interface | `GitRun`, the one way a question runs git, and `GitFiles`, the one way a question reads the disk itself (rule 4a); the request and reply values they take and answer; their stand-ins and their contract suites | data |
| `ccvcslib-git-run` | implementation | `GitFiles` with the real file system; `GitRun` with real processes: finding and starting git (section 29), the slots and the cap (section 6), the limits (section 1, rule 7), stopping (section 11), the Windows job | data, text, run-api |
| `ccvcslib-questions` | logic | each question: its refusals before git runs, git's arguments, the run through `GitRun`, any file it reads through `GitFiles`, the answer read from the output | data, text, run-api |
| `ccvcslib` | program | `GitVcs` and `GitVcsUnder`, which implement `Vcs` by giving each question the real runner; the re-exports of the public API; the end-to-end tests | every crate above |

1. **Kinds and the dependency check.** Each crate states its kind in its manifest (`[package.metadata.ccvcslib]
   kind = "data"`, `"pure"`, `"interface"`, `"logic"`, `"implementation"` or `"program"`). A test in `ccvcslib`
   reads `cargo metadata` and refuses a local dependency the table does not allow. A dependency there before M20's
   waves end is listed in an allowlist that only shrinks, and is empty when M20 is done.
2. **The lowest crate.** A function lives in the lowest crate that covers its callers and is never copied.
3. **Only the program joins.** Only `ccvcslib` depends on `ccvcslib-git-run`, and only it gives the real runner to
   the questions.
4. **`GitRun`.** Its methods are the crate's run entry points: one for each way a run differs in what it answers or
   how it runs. Runs that differ only in a default take it as a field of the one request (the folder, the arguments,
   the policy, the environment, stdin, the limit and the `CallControl`). A field a method does not honour is
   ignored, not refused.

   | Method | What it is | Ignores |
   |---|---|---|
   | `reply` | a plain run answering git's reply | |
   | `output` | a run answering stdout and stderr both | |
   | `counted` | a counted stream | stdin |
   | `object_heads` | `(request, max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError>`: a `cat-file --batch` stream, each object kept to its first bytes (section 42) | |
   | `signing` | the signing run (section 27) | the limit |
   | `hook` | a hook run (section 9) | stdin, the limit |
   | `no_config` | a run in a fresh run folder with no config | the limit |
   | `lock_paths` | the lock paths (section 11) | |
   | `locks_left_after` | the lock files a stopped call left, from the call's own state (section 11) | |
   | `armed` | whether the thread's call scope is armed | |
   | `program` | the git found once (section 29), or its `VcsError` | |

   Each method keeps today's answer to an argument that is not UTF-8: `counted`, `object_heads`,
   `hook` and `no_config` answer `Failed`.
   - **The stand-in** answers a scripted exit, stdout and stderr per request and records each request; for
     `object_heads` it feeds a scripted stdout through the same cut the real run uses.
   - **The contract suite** runs against `ccvcslib-git-run` (real git, zit) and against the stand-in (zut). It covers
     the exit status; stdout and stderr byte for byte; stdin passed through; the environment set and removed
     (section 37); a limit answering `Unavailable`; a deadline or cancel answering `Stopped`; and a git that cannot
     start answering `Failed` (section 29).
4a. **`GitFiles`.** A question that touches the disk or the process itself, not through git (a `.git` file or
   folder, a folder's entries, a slot token, a path's kind, a temporary index, a lock, a message file, the home
   folder, an absolute path), does it only through `GitFiles`, never with `std::fs`, `std::env` or
   `std::path::absolute` in `ccvcslib-questions`. Its methods are the operations those questions use today, and
   each answers the same values and errors the inline call answers now, so no question's outcome changes:
   - reads: `read_bytes`, `read_dir`, `kind(path, follow)` (`follow` false for a check that does not follow a
     link), `exists` (follows links);
   - writes: `write`, `copy`, `rename`, `create_new`, `remove_file`, `create_dir`, `remove_dir_all`, `temp_dir`,
     `fresh_name(dir, stem)` (a path in `dir` whose name starts with `<stem>-` and at which nothing exists when
     asked, no link included; each call answers a different path; it creates nothing and never fails);
   - the process: `home` (`HOME`, then `USERPROFILE`), `absolute(path)` (against the process's folder).
   - **The stand-in** answers scripted contents, entries, results and errors per path and records each call. A
     path below a scripted file answers `NotADirectory`, as the real folder does on macOS and Linux; a path not
     scripted answers `NotFound`. It walks a path as the real folder does on macOS and Linux (Coord-lib #6189):
     - every proper ancestor of a scripted path is a folder, though not scripted itself, both for walking down and
       for `..`, and also when it is where the path ends, reached directly or through `..` (Coord-lib #6198):
       `kind` answers `Folder`, `exists` true, `canonical` the folder, and `read_dir` its direct children, each
       once;
     - a scripted file, a refused file included, is a file: a path below it, or `..` from it, answers
       `NotADirectory`;
     - a folder scripted as unreachable answers its error for any path through it (`PermissionDenied` for a denied
       folder);
     - a parent that is neither scripted nor the ancestor of a scripted path answers `NotFound`;
     - `.` is the process's folder, a folder whatever is scripted, absolute keys only included (Coord-lib #6240):
       `kind` answers `Folder`, `exists` true, `canonical` what `absolute(".")` answers, and `read_dir` the direct
       children of the relative scripted paths, each once, empty when there are none; the empty path still answers
       `NotFound`;
     - a leading `..` of a relative path is kept, not dropped;
     - a link followed by `/` (`link/`) is followed as a folder;
     - `rename(from, to)` acts as `rename(2)` (Coord-lib #6266): parents are walked as above, but neither final
       entry is followed, so a link is moved or replaced as itself. Every refusal is decided before anything
       changes: a non-folder over a folder answers `IsADirectory`; a folder over a non-folder `NotADirectory`; a
       folder over a folder that has entries `DirectoryNotEmpty`; a folder into itself or its own descendant
       `InvalidInput`. The same path answers `Ok` and changes nothing. A non-folder replaces a non-folder, and a
       folder replaces an empty folder, carrying its whole listing below the new name;
     - `copy(from, to)` reads its source first, following links, as `fs::copy` does (Coord-lib #6269): a source
       that is not a readable file answers its own error and the destination is never looked at; a source that is,
       a link to one included, then meets the destination, and a folder there, scripted or implicit, answers
       `IsADirectory`.
   - **The contract suite** runs against `ccvcslib-git-run` (a real temporary folder, zit) and against the stand-in
     (zut): one row per method, each with its success and its refusal (`fresh_name`, which has none, with two
     calls answering two different unused paths).
   - Questions' composite runs and helpers (the temporary index and its run folder, the fill through an own index,
     the commit message file, and the like) live in `ccvcslib-questions` over `GitRun` and `GitFiles`.
   - Until a question moves onto `GitFiles` in its wave, its inline reads stay and its edge is on rule 1's allowlist.
5. **Tests by kind.**
   - `ccvcslib-data` and `ccvcslib-text` test their functions (zut).
   - `ccvcslib-questions` tests each question on the stand-in (zut): the arguments sent and the answer read from
     the scripted output.
   - `ccvcslib-run-api` and `ccvcslib-git-run` run the contract suites of `GitRun` and `GitFiles`.
   - `ccvcslib` keeps the end-to-end tests (`tests/vcs`), against real git:
     - the `Vcs` contract against `GitVcs` (house design rule 6): every question once;
     - every case this spec names as git's behaviour: a case it says is checked on git, and a test that asserts
       what git writes or leaves on disk (the `A test:` lines of sections 5 and 17 among them).
     A case a section lists that is the crate's own mapping (which path, refusal or value it answers, proven by a
     zut on the stand-in) has no test here. Each section's test list names only cases of the first two kinds.
   - Each crate has a `CONDITIONS.md`. Each public function gets one line per condition it must meet, and each line
     names its test. A test with no condition is removed.
6. **Publication.** Every crate is published on crates.io with `ccvcslib`'s version, all released under one tag
   (`cargo publish --workspace`, which publishes in dependency order). The layer crates are published so that
   `ccvcslib` can be. Their public items serve `ccvcslib` and promise nothing to anyone else: a caller depends on
   `ccvcslib` only. A field of a public value that another layer crate must read stays private to its crate, behind
   a read-only accessor hidden from the docs (`CallControl::deadline_after`, `cancel_handle` and `git_limits`, section 50); its builders stay
   the only way to set it, and a caller cannot build the value by literal.
7. **Jin.** `jin.toml` declares `[feedback] programs = ["ccvcslib"]` and `interfaces = ["ccvcslib-api",
   "ccvcslib-run-api"]`.
8. **Where a question lives** (section 1, rule 1) moves with the waves: its logic in `ccvcslib-questions`, its
   parsers in `ccvcslib-text`, its answer types in `ccvcslib-data`, its integration tests in `ccvcslib`'s
   `tests/vcs`.

## 39. A folder's lineage (Bob 2026-12-20, creator #2816; for Ting)

Asked by Bob through creator (#2816) and Ccvcslib-Orc (#2817), for Ting's layered index (Bob's overlay brief of
2026-12-20): Ting keeps one store per layer and walks the chain from the nearest layer out, so it asks for a
folder's layers in one form, whatever the backend. Three new questions on `VcsReads`, so a new feature. They are
built in `ccvcslib-questions` over `GitRun` and `GitFiles` from the start (section 38).

- **93. `lineage(dir) -> Lineage`** (`VcsReads`). `Lineage` is `Flat` or `Layers(Vec<Layer>)`.
  - **`Flat`:** `dir` is a folder that no repository holds: no layers, no parent, one plain store. A `dir` that
    does not exist answers `NotAWorkingCopy` (section 26).
  - **`Layers`:** ordered from the origin down; the last layer is `dir`'s own (its `HEAD`). `depth` is the number of
    layers above `dir`'s own, `layers.len() - 1`, and is a method on `Lineage` (`Flat` has depth 0).
  - **`Layer { branch: Option<String>, commit: Revision, base: Option<Revision>, changes: Vec<LayerChange> }`:**
    `branch` is the local branch's short name (`None` for a detached `HEAD`); `commit` is its tip; `base` is the
    merge base of `commit` and the layer above's `commit` (`None` for the origin, and when the two share no
    history); `changes` are the paths whose content differs between the layer above's `commit` and this `commit`,
    as the two trees stand (Designer-Ting #2828): laid over the layer above, they give this layer's tree, also
    when this layer is behind the one above. `base` stays, so a caller can tell a layer behind the one above.
  - **`LayerChange { path: String, kind: Added | Modified | Deleted, blob: Option<Revision> }`:** `path` as
    `ChangedPath.path` holds it, with section 1 rule 4's rules for every path git stores (as questions 46, 59 and
    63 take them); a rename is a `Deleted` and an
    `Added` (no rename detection); a type change is `Modified`. `blob` is the object id of the path's content in
    this `commit` (`Added` and `Modified`; `None` for `Deleted`), as question 76 answers an id. The origin's
    `changes` are empty: Ting holds the origin whole. A `diff-tree` path or header that is not UTF-8 makes the
    answer `Failed`, as `path` is a `String` (question 46 asks such a path; no lineage answer holds one).
  - **The layer above** a layer whose branch is `b` is the first of these that names a local branch that exists:
    1. `branch.<b>.ccvcslibParent`, a local branch's short name: the parent the tool that made `b` recorded;
    2. `b`'s upstream when it is local (`branch.<b>.remote` is `.` and `branch.<b>.merge` names
       `refs/heads/<p>`);
    3. the trunk, `ccvcslib.trunk` (a local branch's short name), when `b` is not the trunk.
    A detached `HEAD` has only 3. The chain stops at a layer with none, or when a branch comes round again; with
    none of the three set, the answer is one layer, depth 0. The keys are read from the repository's config as
    git reads it. The crate decides no team's naming: the repository or the tool that makes its branches sets
    the keys (`git config branch.<b>.ccvcslibParent <p>`, `git config ccvcslib.trunk <t>`), and git ignores them,
    so they move no ref and change no pull or push.
  - **Committed state only.** Edits not committed are not in any layer. An unborn `HEAD` (no commit yet) answers
    `Failed("no commit")`, for 93 and 93a alike.
  - **Runs:** reading the config and the refs, one `merge-base` and one `diff-tree -r --no-renames -z` (full ids)
    per layer below the origin. `Flat` and the missing folder run no git that writes anything.
- **93a. `lineage_along(dir, above: &[&str]) -> Lineage`** (`VcsReads`). The same answer, with the layers above
  `dir`'s own named by the caller, origin first, as local branch names, instead of read from the upstreams. `dir`'s
  own layer is still its `HEAD`. Refused before git runs: an empty name, or a name `check-ref-format --branch`
  refuses. A name that is no local branch answers `Failed` with git's exit code and first line. An empty `above`
  answers one layer.
- **93b. `lineage_watch_paths(dir) -> Vec<PathBuf>`** (`VcsReads`). The paths to watch so that any change that can
  change `lineage(dir)` changes one of them, as question 86 answers for HEAD and with its rules (where the files
  are, each backend, every path given exists when read, a change does not always mean the lineage changed, ask
  again after any change): question 86's answer for `dir`, then the common dir's `config` and, when present, the
  own git dir's `config.worktree`, then for each branch in the chain (and the trunk, when set) the path question
  86 gives for the branch HEAD names. `Flat` answers no paths.
- **Checked on git:** 93 and 93a on a chain develop -> zone -> request with `ccvcslibParent` set, with upstreams
  set, with only `ccvcslib.trunk` set, with none set, a detached `HEAD`, a deleted and a renamed path, a zone
  behind develop (its `changes` restore develop's newer files to the zone's content; its `base` is older than
  develop's tip), each path of 93b changing when a branch in the chain gets a commit or a key is set, a
  folder outside any repository (`Flat`), and a sparse request folder (its `changes` include paths it does not
  hold).
- **Setting the keys** (Orc-Wuji #2837, Orc #2838). A tool that makes its branches records the parent and the trunk
  through two questions named for those keys alone. The crate gives no general config write: a caller-named key
  could set one that makes git run a program (`core.fsmonitor`, `core.hooksPath`, an alias), which no question
  should open.
  - **94. `set_branch_parent(dir, branch: &str, parent: Option<&str>) -> bool`** (`VcsWrites`). `Some(p)` sets
    `branch.<branch>.ccvcslibParent` to `p`; `None` removes it. Answers whether the config changed: `false` when the
    key already held `p`, or when `None` found no key.
  - **95. `set_trunk(dir, trunk: Option<&str>) -> bool`** (`VcsWrites`). The same for `ccvcslib.trunk`.
  - **Where.** The repository's own config only (`git config --local`, the common dir's `config`, so every linked
    working copy sees it); never the worktree, global or system config.
  - **Refused before git runs:** a `branch`, `parent` or `trunk` that is empty, starts with `-`, or holds a NUL, a
    line break or a space is `Failed("not a branch name")`; then a name `git check-ref-format --branch` refuses is
    `Failed` with its first line. The branches need not exist: `lineage` skips a parent that names none.
  - **The runs.** Bounded (section 1, rule 7). Read the key (`git config --local --get`; exit 1 is no key); when
    the value differs, set it (`git config --local <key> <value>`) or remove it (`git config --local --unset
    <key>`). After a removal, when no key is left in its section (`branch "<branch>"` or `ccvcslib`, read from
    `git config --local --list --name-only -z`), the section is removed (`git config --local --remove-section`), so
    no empty `[branch "<b>"]` is left behind. Another git holding the config's lock is `Failed` with git's exit
    code and first line; the caller may ask again.
  - **Checked on git:** set, set the same value again (`false`), change, remove, remove again (`false`), the empty
    section removed while a section holding another key (an upstream) is kept, a branch name with a `/` and a `.`,
    asked from a linked working copy (the common config changes), and the lock held.

## 40. Question 13's entries carry their size (Designer-Ting #2848)

Asked by Designer-Ting (#2848) through Ccvcslib-Orc (#2849): Ting estimates a cold build's memory from the count and
size of a revision's files, and skips a file over its size limit before `stored_contents` (14) loads it. A new
feature; it ships with the lineage tag or later.

- **`RevisionEntry::size(&self) -> Option<u64>`.** `files_at_revision` (13) gives each `File`, `ExecutableFile` and
  `Link` entry the size in bytes of its stored object (a link's: its target's length); a nested repository's is
  `None`, and so is any entry from a system that cannot say.
- **No signature changes.** The size is a crate-visible field read through `size()`, as `kind` is read through
  `kind()`. `RevisionEntry` has never been buildable by a struct literal outside the crate (its `kind` is
  crate-visible since 1.0.0), so no caller breaks. `RevisionEntry::new` keeps its arguments and gives `None`. The
  question sets the size through `#[doc(hidden)] pub fn with_size(self, size: Option<u64>) -> RevisionEntry`, which
  changes only the size.
- **The run.** The same one run, with `-l`: `git ls-tree -r -l -z <revision>`, which prints the size between the id
  and the tab, right-aligned with spaces, and `-` for a nested repository. A size that is neither digits nor `-` on
  a file or link, or `-` on one, makes the answer `Failed`, as an unknown mode does.
- **Checked on git:** an empty file (0), a file, an executable file, a link (its target's length), a nested
  repository (`None`). Parsed, not checked on git: a file over 4 GiB's size printed whole.

## 41. Question 57 keeps base's value for every entry outside the cone (creator #3401; Wuji #16036)

Asked by Wuji (Orc-Wuji, through creator #3401 and Ccvcslib-Orc #3402): the likely cause of a sparse save that lost
data (Wuji #16036). In a partial copy, question 57 took a file on disk outside the cone at a path `base` holds, so a
save recorded whatever stale file sat there in place of `base`'s value. Wuji's designer ruled that the save keeps
`base`'s value there.

- **Outside the cone, `base` wins at every path it holds.** In a partial copy, each entry of `base` outside the cone
  keeps `base`'s mode and id, whether a file is on disk at its path or not, and whatever that file holds. A file on
  disk outside the cone at a path `base` does not hold is still taken (a new file), and the reply is still never
  `Failed` for a path outside the cone. A new file under a path `base` holds outside the cone as a file is not
  taken: `base`'s file stands.
- **Inside the cone, and in a full copy, nothing changes.** Excludes are unchanged too.
- **The build.** After `add --sparse -A`, `base`'s mode and id are written back over each of `base`'s entries
  outside the cone with one `update-index --index-info` on the temporary index, then `write-tree`. The set written
  back is the list of entries the build gave the skip-worktree marking, never the marks read back from the index:
  on git 2.54 the add clears the mark on an entry whose file is on disk (`outside/over`), so the marks miss exactly
  the entries this section protects (Coord-lib #3415). The write-back is an index writer on the private index, so it is bounded and never taken as stuck,
  as `read-tree` is (section 1, rule 7). A file on disk at such a path is still read and hashed by the add; its
  blob is left unused.
- **Checked on git 2.54:** cone `src`, `base` holding `outside/kept` and `outside/over`; on disk a new
  `outside/new`, a stale `outside/over` and an edited in-cone file. `add --sparse -A` alone took the stale
  `outside/over`. With the write-back: `outside/kept` and `outside/over` as `base` has them, `outside/new` taken,
  the in-cone edit taken. With `outside/over/x` new on disk below `base`'s file `outside/over`: the tree holds
  `outside/over` as `base` has it and no `outside/over/x`.
- No signature changes.

Test: `files_as_tree_takes_files_outside_sparse_cone` (`tests/vcs/git_vcs_tree_writes.rs`) answers `outside/over` as
`base` holds it (`over base`), with its other rows unchanged.

## 42. Paths as stored in question 13, and the first bytes of stored objects (1.3.0; Bob 2026-12-22, creator #3569)

Asked by Ting (Orc-Ting, store #31930 and #39317, through creator #3541 and Ccvcslib-Orc #3543). Bob put both on
1.3.0's list (creator #3569). Ting walks a revision with question 13, skips a file over its size limit (section 40),
and reads the first line of each entry it keeps. Two things stop it. One name that is not UTF-8 makes question 13's
whole answer `Failed`. And question 14 reads each object whole.

- **Question 13 answers every entry, whatever bytes its name holds.**
  - **`RevisionEntry::path_bytes(&self) -> &[u8]`** is the entry's path exactly as the revision stores it, from the
    top of the working copy, folders separated by `/`. It is the same on every system.
  - **`path`** is unchanged for a name that is UTF-8: the same text as `path_bytes`, so on a revision whose names are
    all UTF-8 the answer is the one 1.2.0 gives. For a name that is not UTF-8, `path` is the name as text, each
    invalid sequence replaced by U+FFFD (as `String::from_utf8_lossy` gives it). It is shown, never used to reach
    the entry. A caller that reads or writes an entry by its path uses `path_bytes`, or `id` with question 14 or 96.
  - **No existing signature changes.** The bytes are a crate-visible field read through `path_bytes()`, as `size`
    is read through `size()` (section 40). `RevisionEntry` cannot be built by a struct literal outside the crate, so
    no caller breaks. `RevisionEntry::new` keeps its arguments and takes the bytes from `path`. The question sets
    the bytes through `#[doc(hidden)] pub fn with_path_bytes(self, bytes: Vec<u8>) -> RevisionEntry`, as it sets
    the size through `with_size` (section 40).
  - **The run** is unchanged: the same one `git ls-tree -r -l -z <revision>`. With `-z`, git prints each path
    unquoted, as stored. The record's header (mode, type, id and size) is still read as text, and a header that is
    not UTF-8 is still `Failed`. Only the path is read as bytes.
  - **Checked on git 2.54:** for a tree made with `hash-object -w` and `mktree -z`, holding `a.txt`, `caf\xe9`
    (Latin-1, not UTF-8) and `empty`, `ls-tree -r -l -z` printed the path `caf\xe9` as its raw bytes, with no
    quoting. The answer is then three entries: `caf\xe9`'s with `path_bytes` `caf\xe9` and `path` `caf\u{fffd}`,
    and the other two as 1.2.0 gives them. The test makes the tree the same way, with no file on disk, so it runs on
    every system.
- **96. `stored_contents_up_to(dir, ids: &[String], max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError>`**
  (`VcsReads`, and on `Vcs` as question 14 is: a default answering `Unavailable`, forwarded by the blanket
  `VcsReads` impl, and answered by `GitVcs` and `GitVcsUnder`).
  - **The answer.** For each object `ids` names, in that order with repeats kept, its first `max_bytes` bytes: the
    whole object when it is shorter. `max_bytes` 0 answers an empty vector for each id, and every id is still
    checked to exist.
  - **The same rules as question 14.** Each id must be an object id, checked before git runs (`Failed("not a
    revision id")`). No ids is an empty answer without running anything. An id with no object is `Failed`. It runs
    with the same environment: stored bytes, never a replace ref's, and no lazy fetch in a partial clone.
  - **Memory is bounded per object.** The answer holds at most `max_bytes` bytes of each object, so it grows with
    the number of ids, plus one read buffer. The rest of each object is read from git and dropped as it arrives,
    never held. A header line longer than 1024 bytes is `Failed`, so a corrupt stream with no newline cannot grow
    memory (a real header is at most about 100 bytes). So a 500 MB blob costs a buffer,
    not 500 MB. Ting reads a first line with `max_bytes` 4096 and cuts at the first `\n` itself. The question knows
    nothing of lines.
  - **The run.** One `git cat-file --batch`, ids on stdin, through the new `GitRun` method `object_heads(request,
    max_bytes)` (section 38, rule 4). It reads each `<id> <type> <size>` header, keeps the first `max_bytes` bytes
    of the `<size>` that follow, and reads past the rest and its newline. A `<id> missing` line is `Failed`, as
    question 14 answers it. A header it cannot read is `Failed`. Checked on git 2.54: the framing is `<id> <type>
    <size>\n`, the bytes, then `\n`; an empty object is `<id> blob 0\n\n`; an absent id is `<id> missing\n`. No
    time limit (`GitLimit::Unlimited`), as question 14 has: how much git sends is the caller's. Only a caller's
    deadline or cancel handle (section 11) stops it.
  - **One cutter, in `ccvcslib-run-api`.** The cut is one pure function that reads a `cat-file --batch` stream as
    it arrives and keeps each object's first `max_bytes` bytes. It lives in `ccvcslib-run-api`, the lowest crate
    covering its two callers: the real `object_heads` in `ccvcslib-git-run` and the stand-in in `ccvcslib-run-api`
    itself (rule 2). The layer table is unchanged: `ccvcslib-run-api` still depends on data only.
  - **Its stand-in and contract rows.** The stand-in answers a scripted `cat-file --batch` stdout cut by the same
    function, so the cut is proven in the stand-in's zut and on real git.
    The contract suite runs, against real git and against the stand-in:
    - an object longer than `max_bytes`;
    - one shorter;
    - one exactly `max_bytes` long;
    - an empty object;
    - `max_bytes` 0;
    - a missing id;
    - repeats;
    - a header line over 1024 bytes with no newline.
  - **Reading by a byte path.** Ting asked to read by id or by byte path. No new question is needed for the path:
    question 46 takes a `Path` that is bytes on macOS and Linux and answers the entry's id. Question 13's entries
    carry their id too. Questions 12 and 17 take a `&str` path and are unchanged.
- **A size on each entry.** Question 13's entries carry their size since section 40 (in 1.2.0; Ting's pin f9bbbcf
  predates it). Question 46's `TreeEntry` gains no size: its fields are public, so a caller can build one by
  literal, and a new field would break that caller in a 1.x release (charter, always true 4). A caller that needs
  an entry's size takes it from question 13's answer.
- No signature changes to existing questions. Question 96 is new, so 1.3.0 is a feature release (rule 17).

Tests:
- Question 13 over a revision with a non-UTF-8 name answers every entry, each with its `path_bytes` and `path` as
  above.
- Question 96's contract rows, as listed above.
- Question 96 over an object larger than its read buffer, with a small `max_bytes`, answers the head, and the next
  id's bytes come out right after it. This proves the rest of the first object was read past, not left in the stream.

## 43. The whole sparse set (1.4.0; Ting, creator #3820, Ccvcslib-Orc #3821)

Asked by Ting 1.2 (Orc-Ting, through creator #3820 and Ccvcslib-Orc #3821). Ting needs every sparse pattern of a
working copy, in the order the file holds them, and whether cone mode is on. No question answers this. Question 37
answers only the cone folders, sorted, and is `Failed` on a no-cone copy. Question 84 answers one path at a time.
Question 90 is the signed commit, so this one is 97.

- **97. `sparse_patterns(dir) -> Result<SparsePatterns, VcsError>`** (`VcsReads`, and on `Vcs` as question 84 is: a
  default answering `Unavailable`, forwarded by the blanket `VcsReads` impl, and answered by `GitVcs` and
  `GitVcsUnder`). `SparsePatterns { patterns: Vec<String>, cone: bool }`, a plain struct with public fields, as
  `FileKindSettings` is, in `ccvcslib-data`.
  - **The patterns.** They come from `<git dir>/info/sparse-checkout`, with the git dir found from `dir`'s own `.git`
    as question 84 finds it, so a linked worktree reads its own file. The file is read with no git run. They are the
    patterns git's own reader keeps from that file, in file order, never sorted and never repeated or merged:
    - a UTF-8 byte order mark at the start of the file is skipped;
    - an empty line is dropped, and so is a line starting with `#`. This check comes before the CR and the trailing
      spaces are dropped, so a line of spaces, or a lone CR, is kept as the empty pattern `""`;
    - a CR before each line end is dropped;
    - trailing spaces are dropped unless escaped with `\`, and the `\` stays;
    - everything else is kept as written, `!` and a trailing `/` included.
    A cone file is read the same way, so its answer is its full patterns (`/*`, `!/*/`, `/a/`, ...), not its folders.
    The answer is the file's, whether sparse checkout is on or not, as in question 84. A caller that needs to know
    asks question 79 too. With no file there, the answer is an empty list. Where these words and git differ, the
    test below decides: the answer is git's.
  - **The cone setting.** `cone` is `core.sparseCheckoutCone` as git reads it in `dir`. It comes from one bounded
    read run in `dir`, with section 1 rules 6, 7 and 9 applying as they do to any read:
    `git config -z --type=bool --get core.sparseCheckoutCone`. That reads the configuration git reads there,
    including the worktree's `config.worktree` where `extensions.worktreeConfig` is on, which is where
    `git sparse-checkout set` writes the key. `GIT_CONFIG_PARAMETERS` and `GIT_CONFIG_COUNT` are removed, as for
    question 87. Exit 1 (unset) is `false`, git's default: with the key unset everywhere, `git sparse-checkout
    list` prints the full patterns. A value git cannot read as a boolean is exit 128, `Failed` with git's words.
    `cone` is the setting, not a judgement of the file. When it is true and the file holds patterns that are not
    cone patterns, git warns `disabling cone pattern matching` and matches them as full patterns, and the answer
    is still `cone: true` with those patterns.
  - **Refusals.** A `dir` with no `.git` of its own is `Failed("no .git of its own")`. A patterns file that cannot
    be read for another reason, or that holds a line that is not UTF-8, is `Failed` naming the file.
  - **Calls.** As every call does (section 11), a call given an already-cancelled handle or a zero deadline,
    through `GitVcsUnder`, answers Stopped before anything is read. The config read takes a slot, as any git run
    does (section 6).
  - **Checked on git 2.54:**
    - After `git sparse-checkout set z a b/c`, the file held `/*`, `!/*/`, `/b/`, `!/b/*/`, `/a/`, `/b/c/`, `/z/`.
      `list` printed `a`, `b/c`, `z` (question 37's answer). `git -c core.sparseCheckoutCone=false sparse-checkout
      list` printed the file's seven lines in file order.
    - The key lived in `.git/config.worktree`.
    - A no-cone file holding a comment, a blank line, `/b/c/` with trailing spaces, `\#hash`, `**/*.md` and
      `end\ ` was listed without the comment and the blank, as `/b/c/`, `\#hash`, `**/*.md` and `end\ `.
    - CRLF lines were listed without the CR.
    - A file holding a byte order mark before `/a/`, then an empty line, a line of three spaces, a lone CR and
      `/b/` was listed as `/a/`, `""`, `""`, `/b/`: the mark skipped, the empty line dropped, and the other two
      kept as empty patterns (Coord-lib #3843).
    - With the key unset in every file, `git config --get` exited 1 and `list` printed the full patterns.
    - `maybe` failed with `fatal: bad boolean config value 'maybe' for 'core.sparsecheckoutcone'`, exit 128.
    - After `disable` the file was unchanged and `list` was fatal (`this worktree is not sparse`).
    - A linked worktree set with `--no-cone` had its own file and `core.sparseCheckoutCone` false, while the main
      working copy's stayed true.

Tests (ZITs), each `patterns` equal to the lines `git -c core.sparseCheckoutCone=false sparse-checkout list` prints
on the same copy, and each `cone` equal to `git config --type=bool --get core.sparseCheckoutCone` there (exit 1
meaning false):
- a cone copy (`set z a b/c`: the seven full patterns in file order, `cone` true);
- a no-cone copy whose file holds a leading byte order mark, a comment, an empty line, a line of spaces, a lone
  CR, trailing spaces, an escaped `#`, an
  escaped trailing space, `!` patterns, `**` and CRLF line ends;
- a linked worktree with its own patterns and its own `config.worktree` setting, beside a main copy whose answer
  differs;
- `cone` true over a file that is not cone patterns (`cone` true, the patterns as git lists them).

These rows are asserted alone, since `list` is fatal or silent for them:
- after `disable`, the file's patterns;
- no patterns file, an empty list;
- the key unset everywhere, `cone` false;
- `maybe`, `Failed` with git's words;
- a `dir` with no `.git` of its own, `Failed("no .git of its own")`.

## 44. The paths to watch for a change to the sparse set (1.5.0; Bob through creator #3946/#3947, for Ting 1.2)

Asked by Ting (#42950; Designer-Ting's shape, creator #3890), made an active dependency when Bob promoted Ting 1.2's
revision graph to primary work (creator #3946/#3947), through Ccvcslib-Orc (#3950). Ting watches a working copy so it
knows when to read the sparse set again. Question 86 answers this for HEAD and question 93b for the lineage. No
question names the files whose change can change question 97's or question 79's answer.

- **98. `sparse_watch_paths(dir) -> Result<Vec<PathBuf>, VcsError>`** (`VcsReads`, and on `Vcs` as question 97 is: a
  default answering `Unavailable`, forwarded by the blanket `VcsReads` impl, and answered by `GitVcs` and
  `GitVcsUnder`). The paths to watch so that any change that can change `sparse_patterns(dir)` (97) or
  `is_sparse(dir)` (79) changes one of them. It keeps question 86's rules:
  - every path given exists when it is read;
  - a change to one does not always mean the sparse set changed, so the caller reads the set again to know;
  - after any change the caller asks again, since the paths can change (a patterns file or an index made);
  - no path is given twice, and paths are as question 82 gives them (joined to `dir`, not made canonical).
  It answers whether or not the copy is sparse now, since a copy becomes sparse through these same files.
- **Where the files are.** As question 86 finds them. `dir`'s `.git` is read as question 82 reads it. `Folder`: the
  own git dir and the common dir are both `dir/.git`. `Linked`: the own git dir is `admin`, and the common dir is
  `common`, or `admin` itself when `common` is `None`. `Absent` is `Failed("no .git of its own")`, as question 97
  answers it. `Unknown` is `Failed` naming `dir/.git`. The ref backend does not matter: none of these files is a ref
  file.
- **The answer**, in this order:
  1. `<own git dir>/info/sparse-checkout`, the file question 97 reads. When it does not exist, the nearest folder
     above it that exists is given instead: `<own git dir>/info`, else the own git dir. `git sparse-checkout set`
     makes the file, and the folder when it is missing, so the change is seen there.
  2. `<own git dir>/index`, whose skip-worktree marks question 79 reads. Turning sparse checkout off or on rewrites
     it, and `disable` leaves the patterns file as it was, so this is how `disable` is seen. When it does not
     exist (a repository with nothing added yet), the own git dir is given instead.
  3. `<common dir>/config`, when it exists.
  4. `<own git dir>/config.worktree`, when it exists. These two are question 93b's config files, for
     `core.sparseCheckoutCone`.
  Global and system config, and files a config includes, are not given. A watch only makes the caller read again
  sooner, and every read of the set reads it whole (Designer-Ting, creator #3890).
- **No git run.** It reads files only, as question 86 does: it takes no slot (section 6), and section 1's rules 6, 7
  and 9 do not apply. Under `GitVcs::under` (section 11), a deadline of zero or a handle already cancelled answers
  its `Stop` before anything is read. Every file it touches it reaches through `GitFiles` (section 38, rule 4a): the
  `.git` read and the checks that a path exists. A path's entry counts as existing, links not followed, as in
  question 86.
- **Checked on git 2.54:**
  - After `git init`, `.git/info` existed and `.git/index` did not; the first `add` made the index.
  - `git sparse-checkout set a` made `info/sparse-checkout` and `config.worktree`, and rewrote the index and the
    common `config`.
  - `disable` rewrote the index and `config.worktree` and left `info/sparse-checkout` as it was.
  - In a repository made from an empty template there was no `.git/info`; `set --no-cone` made the folder and the
    file.
  - In a new linked worktree the own git dir (`.git/worktrees/<id>`) had its own `index`, and no `info` folder and
    no `config.worktree`. `set b` there made both, `info/sparse-checkout` and `config.worktree`, in that own git
    dir, and made no `config.worktree` in the main copy's `.git`.

Tests (ZITs), each asserting the exact list:
- a full copy with an index and no patterns file (`.git/info`, the index, the config);
- the same copy after `sparse-checkout set` (the patterns file, the index, the config, `config.worktree`);
- a new linked worktree before its own `set` (the own git dir, its index, the common config), and after it (its
  own `info/sparse-checkout`, its index, the common config, its own `config.worktree`).

One test watches each answer's paths across the change it covers (`set`, `disable`, `set --no-cone` and a `git
config --worktree core.sparseCheckoutCone false`) and asserts that one of them changed. The other layouts (no
index, no `info` folder, a separate git dir, no `.git`, a `.git` of other text) are the crate's mapping, proven on
the stand-in (section 38, rule 5).

## 45. Release lines, made from questions already here (Bob 2026-12-24, creator #4482; for Wuji's `add-release`)

Asked for Wuji's `ccwuji add-release` (creator #4075), designed with Wuji as the joint release-lines contract v0.13,
and approved by Bob with no new API (creator #4482). No question is added or changed. What a release line is (its
names, version, policy, plan, rounds and refusals) is Wuji's. ccvcslib answers only the questions below. This
section writes down what Wuji relies on from them, so a later change to any of them keeps it.

- **The questions.**
  - 1 `resolve_revision`: the full commit id a `--from` revision names.
  - 33 `is_valid_ref_name`: whether a branch name Wuji built is one git accepts.
  - 31 `ref_value` and 32 `refs_under`: a local branch's id, and every local branch.
  - 49 `remote_refs`: a remote's branches and their ids.
  - 43 `is_ancestor`: whether a branch holds a planned id. An unknown commit is `Failed`, never false.
  - 68 `fetch_ref`: a remote commit fetched into a ref the caller owns, so the store holds it before a write.
  - 52 `move_refs`: the local branches made, `MustNotExist`, in one transaction.
  - 69a `push_refs_atomic`: the branches published to one remote, `MustNotExist`, in one atomic push.
  - 72 `OperationLabel`, on 52 and 69a, for the repository's hooks and guards.
- **Read every branch before writing.** Neither write tells the caller the state of a ref it did not report, so a
  caller that needs every branch's state reads each one first: locally with question 31, on each remote with one
  question 49. Nothing in ccvcslib reads for the caller after a write. Locally, `Moved` is git's report that the
  transaction committed. On a remote, `Pushed` and `UpToDate` are the remote's own report of each ref.
- **`Stale` names the first.** Question 52's `Stale { name }` names the first ref, in the order given, that was not at
  its expected value, and nothing moved. It says nothing about any other ref in the call.
- **A same-id guard.** A move `At(id) -> Some(id)` in question 52, or a push of `id` under `PushCheck::At(id)` in
  question 69a, writes nothing to that ref and makes the whole call fail if the ref is no longer at `id`. A caller
  puts one beside its creates for each branch it read as present. Neither question refuses equal ids before git
  runs.
  - **Locally,** git checks the guard under the ref's own lock, so a change at any time up to the commit fails the
    transaction: `Stale`, and nothing moved. When it holds, the answer is `Moved`, and the guarded ref's file and
    reflog are as they were.
  - **On a remote,** an unchanged ref is not sent, so git checks its lease only against the refs the remote advertised
    when the push began. A change before that answers `Refused(Stale)` for that ref and `Refused(Other("atomic push
    failed"))` for the others, and nothing moves. A change after the advertisement and before the remote commits the
    push is not caught: the creates can land with the guarded ref gone. When it holds, the guard answers `UpToDate`.
- **All or none.** Question 52 moves every ref or none. Question 69a, on one remote, moves every ref it sends or none.
  Nothing is atomic across remotes, and nothing is pushed ref by ref: a remote without atomic push is `Failed` with
  git's message (section 14).
- **A rejection is `Ok`; every other failure is `Err`.** When the remote rejects the push, question 69a answers `Ok`
  with one outcome per ref, as section 14 and question 69 give them (for a release line: `UpToDate` for a ref already
  at the pushed id, `Refused(Stale)` for a ref whose check failed, `Refused(Other("atomic push failed"))` for the
  rest), and the remote holds what it held. Every other failure
  is `Err(Failed(text))` with git's words, and the remote's state is not known: a remote without atomic push, a lost
  connection, a refused login and a local pre-push hook alike. ccvcslib does not tell these apart. A caller learns
  the remote's state by reading it (question 49).
- **What stays out.**
  - A question that makes a whole release line: it would give no stronger guarantee, since the advertisement limit is
    git's push protocol (ADR 0101).
  - Host-only features (branch protection, the default branch, release pages), which are not git (charter).
  - Questions 94 and 95 (section 39) stay unbuilt, and there is no question to set a branch's upstream.
- **Checked on git 2.54:**
  - Locally, `update <ref> X X` beside a `create`, with the ref at X, committed both and left the guarded ref's file
    and reflog as they were. With the ref moved to Y, or deleted, git refused the whole transaction (`cannot lock ref
    ... is at Y but expected X`), and the create was not made.
  - On a remote, an atomic push of X to a branch already at X, leased at X, beside a new branch, printed `[up to
    date]` and `[new branch]`. With that branch moved to Y, it printed `[rejected] (stale info)` and `[rejected]
    (atomic push failed)`, and the remote kept Y and no new branch.

Tests (ZITs). The refused cases are already tested: `move_refs_transaction_and_stale_order` in
`tests/vcs/git_vcs_ref_writes.rs` (a moved same-id guard is `Stale` naming the first, nothing moved), and
`push_refs_atomic_reports_outcomes_and_changes_all_or_no_refs` in `tests/vcs/git_vcs_remote_writes.rs` (a moved
same-id lease is `Refused(Stale)`, an unchanged one `UpToDate`, the rest `atomic push failed`, the remote unchanged).
Two rows are added for the accepted cases:
- in `git_vcs_ref_writes.rs`: a same-id guard beside a `MustNotExist` create answers `Moved`; the new branch is made
  and the guarded ref is unchanged;
- in `git_vcs_remote_writes.rs`: an atomic push of a `MustNotExist` create beside an unchanged same-id lease answers
  `Pushed` and `UpToDate`; the remote holds the new branch and the guarded ref is unchanged.

## 46. Which file counts as the git the crate runs (Neon defensive review, creator #4514; Ccvcslib-Orc #4520, Coord-lib #4542)

The crate runs the first git it finds on an absolute `PATH` entry, skipping empty and relative entries (`git_program`;
sections 25 and 29). The spec did not say which file counts as found. Today a file named `git` that cannot be run
counts, so the crate stops at it and the start fails (`Failed`, section 29), even when a later entry holds a git that
runs. An empty `PATHEXT` on Windows gives no name to look for, so the answer is `Unavailable` even when git is
installed.

- **macOS and Linux.** A candidate counts only when, after following links, it is a regular file with at least one
  execute bit set (`mode & 0o111`). Links are followed because an installed git is often a link (Homebrew's
  `/opt/homebrew/bin/git`). A candidate that fails the test is skipped, and the search goes on to the next entry.
- **Windows.** No execute bit is read. A candidate is a regular file, after following links, named `git` plus an
  extension from `PATHEXT`, tried in `PATHEXT`'s order. A `PATHEXT` that is unset, empty, or names no extension once
  empty entries are dropped is taken as `.EXE`.
- **The kept answer.** The crate keeps the git it found and reuses it while the file passes the same test. A kept file
  that no longer passes (removed, or no longer runnable) makes the crate read `PATH` again on the next call, as a
  removed one already does.
- **What changes for a caller.** Nothing changes where the first git on `PATH` runs. Where it does not, a later
  runnable git is found in its place. With no runnable git anywhere on `PATH`, the answer is `Unavailable` (section
  29), where before it was `Failed` naming the file that could not be started. No signature changes.

Tests (ZUTs on `git_on_path` and the kept-file check):
- a non-executable `git` in an earlier entry and a runnable one in a later entry: the later one is found;
- a link to a runnable git: found;
- a kept git whose execute bits are then cleared: `PATH` is read again;
- on Windows, an empty `PATHEXT` and one of only `;`: `git.exe` is found.

## 47. A stored file's size (1.6.0; creator #5765 and #5773, Ccvcslib-Orc #5766, for Ting)

Asked by Ting (store vqnxklzt#8), for its `RevisionFileSource`. Its `metadata(path)` and `read(path)` hold a revision
and a path, with no walk behind them (creator #5773). `metadata` needs the file's size without reading the file.
`read` uses question 17 (`file_bytes_at_revision`), only for a file under Ting's size limit, so it needs nothing new
(Ting Store #40382, creator #5826). Where Ting walks a revision it already has each entry's size from question 13 (section 40), and asks nothing new.

- **99. `stored_file_size(dir, revision: &Revision, path: &Path) -> Result<Option<u64>, VcsError>`** (`VcsReads`, and
  on `Vcs` as question 96 is: a default answering `Unavailable`, forwarded by the blanket `VcsReads` impl, and
  answered by `GitVcs` and `GitVcsUnder`).
  - **The answer.** The file's size in bytes as stored; `None` when `revision` holds nothing at `path`. No byte of the
    file is read.
  - **`revision`** is a commit or tree id, 40 or 64 hex digits, checked before git runs (`Failed("not a revision
    id")`), as question 46's `tree` is.
  - **`path`** is from the root of `revision`'s tree, with question 46's rules: bytes on macOS and Linux, so a name
    that is not UTF-8 is reachable (elsewhere one that is not Unicode is `Failed` before git runs); a path starting
    with `-` is taken as it is; an empty path, one ending in `/` or one holding a NUL is `Failed` before git runs.
    A path with a `.` or `..` segment is `Failed("not a usable tree path")` before git runs: no tree entry can
    hold one, and git would resolve `<revision>:./x` or `<revision>:../x` against `dir`, not the tree's root
    (Kong's check, Coord-lib #5846). Questions 46 and 99 share this one check, so they agree.
  - **What counts as a file.** The entry at `path` must be a blob: a file or a link (the link's own bytes, its target
    text; it is not followed). A folder or a submodule entry at `path` is `Failed("not a file")`.
  - **The same environment as question 14:** stored bytes, never a replace ref's, and no lazy fetch in a partial
    clone. A blob missing from a partial clone is `Failed`. git prints the same `<revision>:<path> missing` record
    for an absent path and for an absent blob, so only on a `missing` record the question runs question 46's bounded
    `ls-tree` (which reads no blob): an entry there is `Failed`, no entry is `None`. A found file costs one run; a
    missing one costs two.
  - **The run.** One `git cat-file --batch-check -Z` through `GitRun::reply`, bounded: its output is one short
    record. git reads the object name `<revision>:<path>` from stdin, never from an argument, so the path's bytes
    reach git as they are; with `-Z` input and output records end in NUL, so a path holding a newline cannot break
    the framing. Checked on git 2.54: `--batch-check -Z` answers `<id> <type> <size>\0`, and `<revision>:<path>
    missing\0` when nothing is there. `-Z` is in git 2.43, under the 2.46.0 floor (section 24). A record that cannot
    be read is `Failed`. Its parser is one pure function in `ccvcslib-text`, the lowest crate covering its one caller
    (rule 2).
- **Unchanged.** Question 96, its cutter and `GitRun::object_heads` are unchanged. No existing signature changes.
  One new question, so 1.6.0 is a feature release (rule 17).

Tests:
- Question 99: a file; an empty file (`Some(0)`); a link (its target's length); nothing at the path (`None`); a
  folder (`Failed`); a malformed revision and an empty path (`Failed` before git runs); a non-UTF-8 name (macOS and
  Linux; the tree made with `mktree -z`, as in section 42); a name holding a newline; `./x`, `../x`, `a/./b` and `a/../b` (`Failed` before git runs, here and in
  question 46); `.x` and `..x` (names, asked as they are); in a `blob:none` partial clone,
  a file whose blob is absent (`Failed`) and a path with nothing there (`None`).

## 48. Questions 4, 5 and 6 answer paths as stored (1.7.0, internal; creator #5918 and #5922, Ccvcslib-Orc #5920 and #5924, for Ting)

Question 4 (`files`), question 5's `ignored_folders` and question 6's `untracked_folders` and `nested_repositories`
answered names as `String`, read from git's `ls-files -z` output with every byte that is not UTF-8 replaced by U+FFFD.
A name that is not UTF-8 so came back as a name that exists nowhere: checked on git 2.x on macOS, index names
`caf\xe9` and `caf\xff` both came back as `caf\u{FFFD}`, two files as one name; and question 4's skip-worktree check
looked for that false name, so on Linux a present non-UTF-8 skip-worktree file was left out (creator #5918). Creator's
ruling (#5922): preserve exact bytes in native path APIs, never substitute.

- **The answer types.** `WorkingCopyFiles`' `tracked`, `nested` and `untracked` become `Vec<PathBuf>`, and
  `untracked_folders`, `ignored_folders` and `nested_repositories` answer `Result<Vec<PathBuf>, VcsError>`. Each path
  is relative to `dir`, in the order git printed it, as before.
- **The bytes.** On macOS and Linux each path holds the bytes git printed for that entry, exactly, as question 15's
  `TrackedEntry.path` and question 27's entries do. Elsewhere one name that is not UTF-8 makes the whole answer
  `Failed`, as question 27's does. No name is ever replaced, and no entry is left out for its name.
- **The message off unix.** A path that is not UTF-8 where paths are not bytes is `Failed("path is not valid UTF-8:
  <entry>")`, the entry written with each byte that is not UTF-8 as `\xNN` (two lowercase hex digits) and every other
  character as it is, so `caf\xe9` reads `path is not valid UTF-8: caf\xe9`. Every question that answers a path gives
  this one message, whether the name came from git's bytes (15, 27 and the others through the shared conversion) or
  from reading a folder on disk (83 and 89, through the same shared writer of the escaped bytes): one message for
  every path answer. Only the text changes; the variant stays `Failed`.
- **A folder entry.** An entry that git prints ending in `/` (an untracked or ignored folder git does not enter)
  keeps its trailing `/` byte in the `PathBuf`, so a caller tells it from a file as before. The whole-folder entry
  (`.` or `./`) is still left out.
- **Recursion into submodules.** Question 4's index listing, and the one question 6's `nested_repositories` reads, is
  one `ls-files -z -s -t --recurse-submodules`: an active submodule's tracked files are listed, prefixed with its path,
  in place of its gitlink; a gitlink git does not recurse into (not initialised, not active) is listed as a `160000`
  entry and answered in `nested`. There is no fallback: a failed recursive listing is `reply_error`'s answer
  (`Failed`, or `NotAWorkingCopy`), never a non-recursive listing in its place.
- **Every gitlink accounted for.** git can leave a submodule out of the recursive listing and still exit 0: checked on
  git 2.54 (Kong #5981), with an active submodule's git folder moved away the recursive listing drops the submodule
  entirely while the plain listing still shows its `160000` gitlink. So the question also runs the plain
  `ls-files -z -s -t` (bytes), and each `160000` gitlink there must appear in the recursive listing either as its own
  `160000` entry (not recursed: answered in `nested`) or as the prefix `<gitlink>/` of recursed entries. A gitlink that
  does neither is checked once more, for an active submodule whose index is empty: `rev-parse --show-toplevel` run in
  `dir/<gitlink>` must answer that folder itself (by bytes, after both are canonicalized, links resolved, since git resolves them:
  on macOS `/var` is a link to `/private/var`), and `ls-files -z` there must
  answer nothing; then the submodule is recursed and holds no entries. Otherwise the answer is
  `Failed("submodule not listed: <gitlink>")`, never a listing without it. The rule holds at every recursed level: for each
  gitlink accounted for as recursed, the plain `ls-files -z -s -t` runs in `dir/<gitlink>`, and each of its gitlinks,
  prefixed `<gitlink>/`, is accounted for against the same recursive listing in the same way, down every level. A
  plain listing that fails in a recursed `dir/<gitlink>`, whatever git's error, is `Failed("submodule not listed:
  <gitlink>")`, never `NotAWorkingCopy` and never an answer without the check (Coord-lib #6025). The crate's own
  stops pass through as they are, since they are not git's answer: `Unavailable` (no git, the stuck limit or the
  process cap) and `Stopped` (the caller's cancel or deadline, section 11), so a cancel is never hidden as `Failed`. A
  gitlink failing at any level is `Failed` naming its whole path from `dir` (checked on git 2.54, Kong #5992: inside
  recursed submodule `a`, a nested submodule `b` whose git folder is gone was dropped, `a/af.txt` still listed, exit
  0). The cost is one plain listing for `dir` and one per recursed submodule, plus the empty-index check only for a
  gitlink that does not appear. Questions 4 and 6's `nested_repositories` share
  this rule, so they recurse into the same gitlinks and fail on the same ones.
- **No decode anywhere.** Each listing is split on NUL as bytes and never passes through text. Question 4's
  skip-worktree check asks for the file at `dir` joined with the path's own bytes, so it looks for the file git named.
- **Unchanged.** What each question lists, its git runs and its limits. A repository whose names are all UTF-8 lists
  the same names. Questions 15 and 27 are unchanged.
- **The version.** A public type change in `Vcs`, `VcsReads` and `WorkingCopyFiles`. The first number stays 1 (rule
  17), so it moves the second: 1.7.0. It stays on `develop`, internal, with no release (creator).

Tests:
- Question 4, real git: tracked `caf\xe9` and `caf\xff` come back as two distinct paths with those bytes (the index
  written with `git update-index -z --index-info`, which takes each path's bytes as they are; macOS and Linux). On Linux (rule 18, file paths: APFS cannot hold such a name): an untracked
  non-UTF-8 file listed with its bytes; a present skip-worktree non-UTF-8 file listed and an absent one left out;
  nothing else left out.
- Questions 5 and 6, real git: `nested_repositories` with a gitlink at a non-UTF-8 path (the index written with
  `git update-index -z --index-info`, which takes each path's bytes as they are); on Linux, `ignored_folders` and
  `untracked_folders` each with a non-UTF-8 folder, kept with its trailing `/`.
- Question 4, real git, a top repository with an active submodule, a deinitialised submodule and index names
  `caf\xe9` and `caf\xff` at both levels: the active submodule's tracked files come back in `tracked`, prefixed, and
  its gitlink is not in `nested`; the deinitialised gitlink is in `nested`; an untracked file inside the active
  submodule is in neither `tracked` nor `untracked`; a tracked file deleted from disk stays in `tracked`; a
  skip-worktree file missing from disk is left out; the four non-UTF-8 names come back distinct, with their bytes
  (the on-disk rows on Linux, rule 18).
- Real git, Kong's two cases (#5981), for question 4 and `nested_repositories`: an active submodule
  whose `.git` file names a missing folder (git 2.54's recursive listing still lists its files from
  `.git/modules/<name>`, exit 0, but the plain listing in it fails `not a git repository`):
  `Failed("submodule not listed: <gitlink>")`; an active submodule whose git folder is moved away (git drops it from the recursive listing, exit 0):
  `Failed("submodule not listed: <gitlink>")`.
- Real git, Kong's nested case (#5992), for question 4 and `nested_repositories`: active submodule `a`
  holding active submodule `b` whose git folder is moved away: `Failed("submodule not listed: a/b")`.
- Real git: an active submodule whose index is empty answers no entries for it and no `nested` entry, not `Failed`,
  also when `dir` is reached through a link (on macOS, under `/var` rather than `/private/var`).
- A repository of UTF-8 names, one not ASCII, answers the same names as before.
- The NUL split as bytes: pure rows for empty entries, `.` and `./`, a trailing `/`, and non-UTF-8 bytes kept.

## 50. The stuck and total git limits are settings (1.8.0, internal; Bob 2026-12-29, CCV-OVERRIDE-RULE option A, creator #6168)

The first rule given its setting under section 1, rule 10. Eight releases (sections 19, 23 and 30 to 34) each lifted
these limits for one git; a caller can now set them.

- **The settings.** Two builders on `CallControl` (section 11), each returning the control and each replacing an
  earlier setting of the same kind: `.stuck_limit(Duration)` and `.total_limit(Duration)`. Both are plain values,
  never read from the environment. `CallControl::default()` sets neither.
- **Defaults.** Unset, the stuck limit is 10 s and the total limit 60 s, as section 1, rule 7 states. A caller that
  sets nothing sees no change.
- **Scope.** Every call through the `GitVcsUnder` that holds the control (`GitVcs::under`), and every git that call
  runs. `GitVcs` itself always uses the defaults. A hook's own questions are a new caller (section 11, Hooks): they
  use their own control, never their parent's settings.
- **Effect.** `.stuck_limit` replaces 10 s for every git that is taken as stuck today (`GitLimit::Bounded`).
  `.total_limit` replaces 60 s for every git that has a total limit today (`GitLimit::Bounded` and
  `GitLimit::BoundedWrite`, the signing `commit-tree` of questions 90 and 91 included). The exceptions of rule 7 stay
  as they are: a git never taken as stuck (`BoundedWrite`) is still never taken as stuck, whatever `.stuck_limit`
  says; a git with no time limit (`GitLimit::Unlimited`: questions 14, 32's `for-each-ref`, 52, 53, 56's `replay`,
  57's `add`, and every working-copy write section 5, rule 3 leaves unlimited) still has none, whatever
  `.total_limit` says. Each limit is still counted from when git starts, after its slot is taken (section 6, item 4).
  A setting may be shorter or longer than its default; the value is used as given (a zero limit gives git up at the
  first look). A deadline (section 11) still stops the call whatever the limits are. The time a run waits for
  git's output to be read once git has ended (in a group of its own) stays tied to the total limit in force, set or
  default, as it is tied to 60 s today (Coord-lib #6188).
- **What a give-up says.** A git given up on still answers `VcsError::Unavailable` and is stopped as rule 7 says.
  The line on stderr names the setting that would change it:
  `[ccvcslib] git <args> in <dir> was stopped: stuck for <n> s (setting: CallControl::stuck_limit).` and
  `[ccvcslib] git <args> in <dir> was stopped: running for <n> s (setting: CallControl::total_limit).`, `<n>` being
  the limit in force, default or set, in exact decimal seconds with no trailing zeros (`10`, `60`, `0.5`, `1.25`;
  Coord-lib #6188), so a whole number of seconds prints as today. The line is printed exactly when it is printed today; only its text gains the
  setting's name.
- **Not covered.** The process cap's N (section 6, item 7: no override; it makes a git wait for a slot and never
  refuses). The other blockers named in section 1, rule 10, which wait for Bob's order.
- **How the layers read it.** `CallControl::git_limits` is a read-only accessor hidden from the docs (section 38,
  rule 6). It returns the two settings as set, each `Option<Duration>`; the builders stay the only way to set them.
- **The test-only shortened bounds stay** (Coord-lib #6192). `SHORTENED_GIT_BOUNDS`, behind `cfg(test)` and the
  `test-support` feature, still shortens the defaults for tests that run plain `GitVcs` or the levels below
  `CallControl` (`wait_bounded`, `git_wait`), where no control reaches. No build without that feature has it, and
  no caller's setting comes from it. A setting made on `CallControl` takes precedence over it. A test of the
  settings themselves uses `CallControl`.

Tests:
- ZUT: the bounds a `GitLimit` gives, unset and set: `Bounded` (10 s, 60 s) and (set, set); `BoundedWrite` (never
  stuck, 60 s) and (never stuck, set total) with `.stuck_limit` set too; `Unlimited` none with both set.
- ZUT: the stop line, both reasons, with a default and with a set value, naming the setting.
- ZUT: `CallControl` builders: each replaces an earlier one; `default()` sets neither.
- ZIT (real git, through `make zone-test-one`): with `.stuck_limit` shorter than a git's quiet time (held on a
  blocked input), the git is stopped and the call answers `Unavailable`; with `.stuck_limit` longer, the same git
  answers; with `.total_limit` shorter than a run, `Unavailable`; with neither set, the run answers as before.
  `GitVcs` with no control answers as before.
