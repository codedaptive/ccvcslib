//! `VcsReads`: the reading questions of `Vcs`, every one no other capability trait holds
//! (docs/spec/SPEC-wuji-questions.md section 12), declared with `Vcs`'s own signatures and a blanket impl over every
//! `Vcs`, each method calling `Vcs`'s.
//! Every method defaults to Unavailable, so a type implementing `VcsReads` directly writes only the methods it
//! answers; each doc is `Vcs`'s own, and its "keeps this default, Unavailable" names this default as well as
//! `Vcs`'s. The blanket impl overrides every method with `Vcs`'s, so a `Vcs`'s answers are never bypassed.
//! The trait is one declaration of its 67 methods with their docs; the split into five traits is fixed by section 12;
//! the blanket impl is its forwarding.

use super::Vcs;
use ccvcslib_data::Lineage;
use ccvcslib_data::{AddedLines, ChangedPath, Changes, ChangesSince, NestedPin, OwnRepository, Revision, RevisionEntry};
use ccvcslib_data::{CheckedOut, CommitDetails, RefValue, SeriesRange, WorkingCopyChanges, IndexEntry, Listing};
use ccvcslib_data::{SiblingWorkingCopy, TrackedEntry, TreeEntry, UncommittedPath, VcsError, WorkingCopyFiles, SystemVersion};
use ccvcslib_data::{CommitSignature, ConfigSetting, FileKindSettings, IgnoreRuleFile, SparsePatterns, WorktreeLink};
use std::path::{Path, PathBuf};

// Each method's doc opens with its question's number ("6. ..."), which markdown reads as a list item and the lint
// then wants the doc's later lines indented under it; the number is the method's question, not a list.
#[allow(clippy::doc_lazy_continuation)]
pub trait VcsReads {
    /// 1. The revision checked out in `dir`'s working copy; an empty answer is Failed.
    /// Tensile's cli asks it for a run's commit and its build id; the fork's `getGitHeadSha` (fork :1657).
    fn revision(&self, _dir: &Path) -> Result<Revision, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 1. The revision a user-given `name` refers to; None when it names none, and None without running anything
    /// for a name beginning with `-`. A system that cannot answer keeps this default, Unavailable. Tensile's
    /// runners, receipts and cli ask it for the commit a name refers to (S-121). The fork's `refExists` (blast/diff.ts:142-145).
    fn resolve_revision(&self, _dir: &Path, _name: &str) -> Result<Option<Revision>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 2. The paths (relative to the working copy's root) that differ between `from` and `to`, which must be
    /// object ids (Failed otherwise, before anything runs). No Tensile call site today (R-24.5 names the question).
    fn changed_between(&self, _dir: &Path, _from: &Revision, _to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 2. The paths below `dir`, relative to it, changed since `since` (a revision id, else Failed, to the working
    /// tree, staged and unstaged, untracked left out; or the last revision's own, None with no parent), renames and
    /// copies as Renamed, and their zero-context patch (None when only the patch could not be read). A system that
    /// cannot answer keeps this default, Unavailable (S-121). A `Revision` answer reads a copy of the working copy's
    /// index, so it never writes `.git/index` or takes its lock; temporary indexes are never split, so nothing is
    /// added to the git dir.
    /// The fork's `diffFiles` and `parseNameStatus` (blast/diff.ts:215-275), its `HEAD~1...HEAD` fallback (:192).
    fn changes(&self, _dir: &Path, _since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 3. The paths below `dir`, relative to it, that differ from the checked-out revision (modified, staged,
    /// deleted, renamed from and to, unmerged, untracked), in the system's order without repeats.
    /// The fork's `gitRepoPrefix` and `collectGitStatus`
    /// (fork :1510-1523, :1718-1734).
    fn dirty_paths(&self, _dir: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 3. Whether tracked content below `dir` differs from the checked-out revision, staged or not, untracked left
    /// out. A submodule whose only change is an untracked file inside it counts as no change; in a repository with no
    /// commit yet, any staged file is a change and nothing staged is none. A system that cannot answer keeps this
    /// default, Unavailable. Tensile's cli asks it whether a run's
    /// working copy is clean (S-121). The fork's `workingTreeMatchesHead` (blast/diff.ts:202-205).
    fn tracked_changes(&self, _dir: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 4. The tracked files, nested repositories and untracked, not-ignored entries listed for `dir`; a skip-worktree
    /// entry whose file is missing under `dir` is left out of the tracked files.
    /// Tensile's cli asks it for a run's untracked files; the fork's `collectGitFiles` listings
    /// (fork :1404, :1421, the skip-worktree drop at :1414) with its `lsFilesStaged` (fork :1338-1344).
    fn files(&self, _dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 5. Whether the working copy `dir` is in ignores `path`; a relative `path` is taken relative to `dir`.
    /// The fork's `isIgnoredByEnclosingRepo` (fork :1484-1495).
    fn is_ignored(&self, _dir: &Path, _path: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 5. The entries the working copy ignores under `dir`, relative to `dir`, the whole-`dir` entry left out: a folder
    /// ignored as a whole is one entry ending in `/`; a folder holding only ignored files is listed as `sub/` and again
    /// with its files (`sub/y.log`); an ignored file in any other folder is listed by itself. The fork's
    /// `listIgnoredDirs` and `listGitIgnoredDirectories` (fork :870-881, :605-630; the latter names its root a second
    /// time, the folder the call already runs in). Callers keep their own filtering.
    fn ignored_folders(&self, _dir: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 5. The ignore-rule files the fork reads for `dir`'s working copy, in reading order: first the exclude file in
    /// the store `dir`'s own store entry names (for a linked worktree that is its per-worktree folder, which git
    /// itself does not read; git reads the common store's; S-103), returned whether or not it exists, then the file
    /// the user configured outside it, a leading `~` expanded with `HOME` (on Windows, `USERPROFILE` when `HOME` is
    /// unset; with no home set, `~` stays as written); empty when neither file applies. A failure to read the configuration is
    /// an Err only when there is no exclude file to return. The caller
    /// keeps the exists check and the reading; the fork's `readGitExcludeExtraPatterns` and `expandUserPath` (fork :567-594, :554-558).
    fn ignore_rule_files(&self, _dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 6. The nested repositories `dir`'s working copy tracks by revision, in listing order.
    /// The fork's `discoverEmbeddedRepoRoots` gitlink pass (fork :1196-1212).
    fn nested_repositories(&self, _dir: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 6. Whether the folder holds a repository of its own, read from the folder's own entry alone: none, one of its
    /// own (distinct code to index), or another working copy of a repository stored elsewhere. A system that cannot
    /// read a folder's own entry keeps this default, Unavailable (S-106). The fork's `classifyGitDir` (fork :903-924).
    fn own_repository(&self, _dir: &Path) -> Result<OwnRepository, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 6. The untracked, not-ignored entries under `dir`, relative to `dir`, the whole-`dir` entry left out: a wholly
    /// untracked folder is one entry ending in `/`. The fork's `discoverEmbeddedRepoRoots`
    /// untracked pass (fork :1179-1190); the caller keeps its `/`-ending and defaults filter.
    fn untracked_folders(&self, _dir: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 7. The store `dir`'s working copy shares with its siblings, joined onto `dir` when git prints it relative (an
    /// absolute one as it is), not canonicalized; NotAWorkingCopy outside one; Failed when the answer is not valid
    /// UTF-8, since such a path cannot be given back faithfully. The
    /// fork's `gitCommonDirAsync` (src/extensions/host/worktree-lifecycle/git.ts:204-207).
    fn shared_store(&self, _dir: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 7. Every working copy sharing `dir`'s store, with the revision each has checked out and (question 38) the
    /// branch, a full ref, None when detached or bare.
    /// The fork's `listGitWorktrees`
    /// (src/extensions/host/worktree-lifecycle/git.ts:228-231).
    fn sibling_working_copies(&self, _dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 8. The root of the working copy `dir` is in, as git prints it less exactly one trailing line feed (not joined
    /// onto `dir`); Failed when the answer is not valid UTF-8, since such a path cannot be given back faithfully.
    /// Tensile's cli and runners ask it for the top of the working copy they work in; the fork's `gitWorktreeRootAsync`
    /// (src/extensions/host/worktree-lifecycle/git.ts:193-196) and `getGitVisibleFiles` (fork :1536).
    fn working_copy_root(&self, _dir: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 9. How many revisions are on either side of `a` and `b` (their symmetric difference); both must be revision
    /// ids (Failed otherwise, before anything runs). The fork's `commitDistance` (src/extensions/host/worktree-lifecycle/git.ts:257-261).
    fn revision_distance(&self, _dir: &Path, _a: &Revision, _b: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 9. The nearest revision shared by `name` and the checked-out revision; None when they share none, or without
    /// running anything for a name beginning with `-`. A system that cannot answer keeps this default, Unavailable.
    /// The fork's merge base (blast/diff.ts:181); S-121.
    fn common_ancestor(&self, _dir: &Path, _name: &str) -> Result<Option<Revision>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 10. Whether the working copy `dir` is in the middle of an operation that rewrites it (S-110). A system that
    /// cannot tell keeps this default, Unavailable, and a caller can read Unavailable as "not mid-operation". No fork
    /// counterpart: the fork's watcher has no such check (S-110).
    fn mid_rewrite(&self, _dir: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 11. The paths the system lists as uncommitted below `dir` (changed, staged, deleted, untracked), each as the
    /// raw bytes it printed, relative to the top level of `dir`'s working copy, with what the working tree holds
    /// there, sorted in the order the fork hashes them; repeats kept. The byte-faithful read a hash of the
    /// uncommitted files needs. A system that cannot answer keeps this default, Unavailable. The fork's `computeUncommittedHash`
    /// (src/extensions/host/fresh/checkpoint.ts:196-230) less its sha256.
    fn uncommitted_paths(&self, _dir: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 12. The text of `path`, relative to `dir` (unlike `uncommitted_paths`' paths, relative to the top level), at
    /// `revision`, which must be an object id (Failed otherwise, before anything runs); None when the revision has
    /// nothing there; a path starting with `-` is taken as it is. A path naming a folder in the
    /// revision answers the system's listing of that folder (git: `tree <name>`, a blank line, then one name per
    /// line), not a file's text. Text, not bytes: the caller
    /// searches it for whole words, and the fork decodes it as UTF-8 with invalid bytes replaced, so a binary or
    /// non-UTF-8 file is answered with U+FFFD in their place. A system that cannot
    /// answer keeps this default, Unavailable. Tools' orphans asks it for each changed file's pre-image (S-121). The
    /// fork's pre-image read (orphans/index.ts:103, with its runner shared/git.ts).
    fn file_at_revision(&self, _dir: &Path, _revision: &Revision, _path: &str) -> Result<Option<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 13. Every file, link and nested repository `revision` holds, whatever folder of the working copy `dir` is,
    /// paths from the top of the working copy, in the system's order. `revision` must be an object id (Failed
    /// otherwise, before anything runs). An entry whose mode is not 100644, 100755, 120000 or 160000 makes the
    /// answer Failed (git ls-tree -r never prints one). A system that cannot answer keeps this default,
    /// Unavailable. Answers what Tensile's receipts ask git for the files a revision holds.
    fn files_at_revision(&self, _dir: &Path, _revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 14. The bytes of the stored objects `ids` names, in that order, repeats kept. Each id must be an object id
    /// (Failed otherwise, before anything runs); no ids is an empty answer without running anything; an id with no
    /// object is Failed. A system that cannot answer keeps this default, Unavailable. Answers what Tensile's receipts
    /// ask git for stored objects' bytes.
    fn stored_contents(&self, _dir: &Path, _ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 96. The first `max_bytes` bytes of each stored object, or all its bytes if shorter, in `ids` order with
    /// repeats kept. The same rules as `stored_contents` apply: even a zero limit checks every id for existence.
    fn stored_contents_up_to(&self, _dir: &Path, _ids: &[String], _max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn stored_file_size(&self, _dir: &Path, _revision: &Revision, _path: &Path) -> Result<Option<u64>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 15. Every path the working copy tracks, whatever folder of it `dir` is, each once, relative to the top of the
    /// working copy, in the system's order, with where its file stands and its kind, from the mode the system records
    /// for the path (so an exec bit or a link holds where the working tree cannot show one). A system that cannot
    /// answer keeps this default, Unavailable. Answers what Tensile asks git for the index listing.
    /// Its CheckedOut entries are the tracked files neither left out of the working copy nor missing from it.
    fn tracked_entries(&self, _dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 17. The bytes of `path`, relative to `dir` (as in `file_at_revision`), at `revision`, which must be an object
    /// id (Failed otherwise, before anything runs), exactly as stored; None when the revision has nothing there;
    /// a path starting with `-` is taken as it is. A path naming a folder in the revision
    /// answers the bytes of the system's listing of that folder (as in `file_at_revision`), not a file's. The bytes form of `file_at_revision`. A
    /// system that cannot answer keeps this default, Unavailable.
    fn file_bytes_at_revision(
        &self,
        _dir: &Path,
        _revision: &Revision,
        _path: &str,
    ) -> Result<Option<Vec<u8>>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 18. For each tracked file whose text differs between `base` and the working tree and that still exists, the lines
    /// added, as runs in the working-tree file, sorted by path, paths relative to the top of the working copy.
    /// `base` must be an object id (Failed otherwise, before anything runs). A file with only removed lines is
    /// listed with no runs; deleted files and files shown without a text difference (binary, mode-only, new and
    /// empty) are absent. Empty `paths` covers the whole working copy; otherwise only those paths, relative to
    /// `dir`. Writes no index: git runs with `-c diff.autoRefreshIndex=false`, so a file whose stat data changed but
    /// whose bytes did not leaves `.git/index` as it was. A system that cannot answer keeps this default, Unavailable.
    fn added_lines(&self, _dir: &Path, _base: &Revision, _paths: &[String]) -> Result<Vec<AddedLines>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 20. Every nested repository the index of `dir`'s working copy records, whatever folder of it `dir` is, each
    /// once, sorted by path, path from the top of the working copy, with the revision it pins (an unmerged one: the
    /// revision of its merged entry, else of its lowest stage). A system that cannot answer keeps this default,
    /// Unavailable. Answers what Tensile's runners ask git for the nested repositories a folder's index records.
    fn nested_repository_pins(&self, _dir: &Path) -> Result<Vec<NestedPin>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 21. The exact bytes of the tracked diff, staged or not, of the repository checked out at `dir` against its
    /// checked-out revision, or against the empty tree when it has none; empty when nothing tracked changed. Its
    /// quoting, file modes, colour, external drivers, text conversion, rename detection, path prefixes and hunk shape
    /// are pinned against the repository's and the user's configuration; `core.abbrev` still sets the length of a text
    /// file's `index` ids, as it does in runners. Writes no index: git runs with `-c diff.autoRefreshIndex=false`, so a
    /// file whose stat data changed but whose bytes did not leaves `.git/index` as it was. A folder that is no
    /// repository is Failed, never a diff against the empty tree. A system that cannot answer keeps this default, Unavailable. Answers what Tensile's runners ask
    /// git for a repository's tracked changes.
    fn uncommitted_diff(&self, _dir: &Path) -> Result<Vec<u8>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 27. The untracked, not-ignored entries under `dir`, relative to `dir`, in the system's order: a nested
    /// repository is one entry ending in `/`. Each name is kept as the system printed it; off unix one name that is
    /// not UTF-8 makes the whole listing Failed. Never decoded lossily, unlike `files(dir).untracked`. Runs with no
    /// time limit: a build id that hashes this listing would be unknown were it stopped. A system that cannot answer
    /// keeps this default, Unavailable. Answers what Tensile's runners ask for a folder's listing and a repository's
    /// untracked paths, and what Tensile's build id asks for the untracked files it hashes.
    fn untracked_entries(&self, _dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 28. The exact bytes of the system's plain diff of the working tree (staged and unstaged tracked changes,
    /// untracked left out) against `base`, which must be an object id (Failed otherwise, before anything runs);
    /// external diff tools off, binary changes included; empty when nothing differs. A caller holding a name resolves
    /// it first (`revision` for the checked-out one, `resolve_revision` for a name). Writes no index: git runs with
    /// `-c diff.autoRefreshIndex=false`, so a file whose stat data changed but whose bytes did not leaves `.git/index`
    /// as it was. Runs with no time limit: a build id that hashes this diff would be unknown were it stopped. A
    /// system that cannot answer keeps this default, Unavailable. Answers what Tensile's build id asks git for the working tree's changes.
    fn working_tree_diff(&self, _dir: &Path, _base: &Revision) -> Result<Vec<u8>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 31. The id the full ref `name` points at (a symbolic ref answers its target's id); None when it is absent, and
    /// None for a corrupt ref, which git cannot tell from an absent one. A `name` not starting with `refs/` is
    /// Failed("not a full ref name") before anything runs; it is never looked up as a short name. A system that cannot
    /// answer keeps this default, Unavailable.
    fn ref_value(&self, _dir: &Path, _name: &str) -> Result<Option<Revision>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 32. Every ref whose full name starts with `prefix` (every ref when it is empty), in the system's order, with
    /// the id it points at, an annotated tag's own id unpeeled. A non-empty `prefix` not starting with `refs/` is
    /// Failed("not a full ref name") before anything runs. A system that cannot answer keeps this default, Unavailable.
    fn refs_under(&self, _dir: &Path, _prefix: &str) -> Result<Vec<RefValue>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 33. Whether `name` is a well-formed full ref name by the system's rules. A malformed name is false, not an
    /// error; a name not starting with `refs/` is not a full ref name, so it is false without running anything. A
    /// system that cannot answer keeps this default, Unavailable.
    fn is_valid_ref_name(&self, _dir: &Path, _name: &str) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 34. The absolute path of the store folder of `dir`'s own working copy: the main working copy's `.git`, a
    /// linked one's `.git/worktrees/<name>`, as the system prints it; NotAWorkingCopy outside one; Failed when the
    /// answer is not valid UTF-8, as in `shared_store` (question 7), which stays the store the copies share. A system
    /// that cannot answer keeps this default, Unavailable.
    fn own_store(&self, _dir: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 35. What `dir`'s working copy has checked out: the full ref its HEAD names (None when detached) and the commit
    /// that stands on (None when the branch has no commit yet), read in one run, so the two stood together. A HEAD
    /// naming a ref outside `refs/heads/` is Failed (git cannot show it in that run). A system that cannot answer
    /// keeps this default, Unavailable.
    fn checked_out(&self, _dir: &Path) -> Result<CheckedOut, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 36. The paths of `dir`'s whole working copy, relative to its top, that differ from the checked-out commit, in
    /// three lists in the system's order: changed (in the index or the files; a rename as its old and its new path),
    /// untracked (each file named, not its folder; an untracked nested repository is the one folder entry, as git
    /// lists it) and conflicted. Ignored files are left out; a clean working copy gives three empty lists. A system
    /// that cannot answer keeps this default, Unavailable.
    fn working_copy_changes(&self, _dir: &Path) -> Result<WorkingCopyChanges, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 37. The cone folders `dir`'s partial (sparse) working copy holds, relative to its top, in the system's sorted
    /// order; an empty cone is an empty list. A working copy that is not partial is Failed (git: exit 128); one whose
    /// patterns are not cone patterns is Failed("not cone mode"). A system that cannot answer keeps this default,
    /// Unavailable.
    fn partial_paths(&self, _dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 39. What `commit` stores: its tree, its parents in order, its author and committer (name, email and date as
    /// git's own reader splits each line, never rewritten by `.mailmap`) and its message. The message is the stored
    /// bytes after the headers' blank line (NUL kept); headers that run to the end of an object ending in a newline,
    /// with no blank line, give an empty message, and headers not ending in a newline are Failed. With a blank line and
    /// an `encoding` header naming an encoding other than UTF-8 (`utf-8` or `utf8`, any case, is UTF-8), the message
    /// is git's log body, re-encoded to UTF-8 where git knows the encoding, and such a message holding a NUL is Failed.
    /// A line in git's own shape (`name <email> seconds +hhmm`, one space each, seconds without leading zeros, a
    /// four-digit offset other than `-0000`) with no encoding header naming a non-UTF-8 encoding gives its stored
    /// bytes, so passing them back to a commit write rebuilds the same id. A commit with no author or committer line
    /// is Failed; a name, email, date or message that is still not UTF-8 is Failed; an id that names no commit is
    /// Failed. `commit` must be a full id, 40 or 64 hex digits, else Failed("not a revision id") before anything runs.
    /// A system that cannot answer keeps this default, Unavailable.
    fn commit_details(&self, _dir: &Path, _commit: &Revision) -> Result<CommitDetails, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 40. The commits `tip` reaches and `base` does not, every parent before its children (topological, oldest
    /// first); empty when `base` is or holds `tip`. Both must be full ids, 40 or 64 hex digits, else Failed("not a
    /// revision id") before anything runs; an unknown commit is the system's own failure, Failed with its exit code.
    /// A system that cannot answer keeps this default, Unavailable.
    fn commits_between(&self, _dir: &Path, _base: &Revision, _tip: &Revision) -> Result<Vec<Revision>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 41. The commits on `tip`'s first-parent line that `base` cannot reach, oldest first; empty when `base` is or
    /// holds `tip`; a `base` that is not an ancestor is still an answer. Both must be full ids, 40 or 64 hex digits,
    /// else Failed("not a revision id") before anything runs; an unknown commit is the system's own failure, Failed
    /// with its exit code. A system that cannot answer keeps this default, Unavailable.
    fn first_parent_line(&self, _dir: &Path, _base: &Revision, _tip: &Revision) -> Result<Vec<Revision>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 42. The best common ancestor of `a` and `b`; None when their histories share none. Unlike question 9's
    /// `common_ancestor`, both are given ids: full ids, 40 or 64 hex digits, else Failed("not a revision id") before
    /// anything runs; an unknown commit is the system's own failure, Failed with its exit code. A system that cannot
    /// answer keeps this default, Unavailable.
    fn merge_base(&self, _dir: &Path, _a: &Revision, _b: &Revision) -> Result<Option<Revision>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 43. Whether `a` is reachable from `b`, `a == b` included. An unknown commit is Failed, never false. Both must
    /// be full ids, 40 or 64 hex digits, else Failed("not a revision id") before anything runs. A system that cannot
    /// answer keeps this default, Unavailable.
    fn is_ancestor(&self, _dir: &Path, _a: &Revision, _b: &Revision) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 44. The stable patch id of `commit`'s change against its first parent (a root against the empty tree): the
    /// same change on any base gives the same id; message, author and dates never change it. None when the change is
    /// empty. The diff flags, `-c` settings and environment the spec lists are fixed, so the user's and the
    /// repository's values for those and the working copy's attributes do not change the id; the repository's own
    /// `info/attributes` and a shallow boundary (a boundary commit reads as a root) still can. `commit` must be a full
    /// id, 40 or 64 hex digits, else Failed("not a revision id") before anything runs. A system that cannot answer
    /// keeps this default, Unavailable.
    fn change_identity(&self, _dir: &Path, _commit: &Revision) -> Result<Option<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 45. The system's comparison of two series of commits (git's range-diff), `old` and `new`, as text for a
    /// reviewer, bytes that are not UTF-8 as U+FFFD, with no colour; the user's injected configuration, replace refs,
    /// grafts and system and user attributes do not shape it. One shared base is the same base in both. Every id must
    /// be a full id, 40 or 64 hex digits, else Failed("not a revision id") before anything runs. A system that cannot
    /// answer keeps this default, Unavailable.
    fn series_comparison(&self, _dir: &Path, _old: SeriesRange, _new: SeriesRange) -> Result<String, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 46. The entry at `path` from the root of `tree` (a tree or commit id), with its id and kind, `Folder` included;
    /// None when `tree` holds nothing at `path`. A link is not followed: the entry is the link itself. `tree` must be a
    /// full id, 40 or 64 hex digits, else Failed("not a revision id"), and a `path` that is empty, ends in `/`, holds
    /// a NUL or (where paths are not bytes) is not Unicode is Failed, both before anything runs; a leading `-` is asked
    /// as a path. An unknown id is the system's own failure, Failed with its exit code. A system that cannot answer
    /// keeps this default, Unavailable.
    fn tree_entry(&self, _dir: &Path, _tree: &Revision, _path: &Path) -> Result<Option<TreeEntry>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 48. The trailers of `message`, in order, each a key and its value, folded values unfolded, by the system's
    /// rules, except that a `---` line does not end the message. Reads no repository and no configuration file at
    /// all (system, user or repository), so no one's trailer settings change the answer; `dir` is not used. A system
    /// that cannot answer keeps this default, Unavailable.
    fn message_trailers(&self, _dir: &Path, _message: &str) -> Result<Vec<(String, String)>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 50. The disk bytes of the stored objects only `refs` reach, no other ref: an upper bound. No refs is 0 without
    /// running anything. Each must be a full ref name, starting with `refs/`, else Failed("not a full ref name"), and
    /// one holding `..`, `@{`, a NUL, whitespace or any of `^ ~ : ? * [ \` is Failed naming it, both before anything
    /// runs; an unknown ref is Failed naming it. A system that cannot answer keeps this default, Unavailable.
    fn bytes_only_reached_by(&self, _dir: &Path, _refs: &[String]) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 51. How many characters `listing` would print, counted as it is read and never held whole; a character is
    /// each byte that is not a UTF-8 continuation byte. Runs with no pager, colour off and no external diff driver;
    /// the rest of the user's configuration shapes the listing as it does plain git, since the count stands for what
    /// plain git would print, and this is the one question, beside question 74's hook runs, that reads replace refs
    /// and grafts as plain git does rather than the stored objects. Leaves the index byte-identical. A system that
    /// cannot answer keeps this default, Unavailable.
    fn listing_size(&self, _dir: &Path, _listing: Listing) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 56. Whether this system can answer `replay_onto`. A system that cannot answer keeps this default, Unavailable.
    fn can_replay(&self, _dir: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 60. `message` with `trailers` added by the system's trailer rules, read with no repository and no
    /// configuration; with no trailers the system still formats the message. A message holding NUL, a key that is
    /// empty, starts with `-` or holds `:`, `=`, a line break or NUL, and a value holding a line break or NUL are
    /// Failed before anything runs. A system that cannot answer keeps this default, Unavailable.
    fn message_with_trailers(
        &self,
        _dir: &Path,
        _message: &str,
        _trailers: &[(String, String)],
    ) -> Result<String, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 71. The version the system reports, asked in `dir`: `found` as reported, vendor suffixes kept, and
    /// `meets_write_floor`, whether it is at least 2.46.0, the write floor, with the suffixes ignored. A version that
    /// cannot be read is Failed. Bounded. A system that cannot answer keeps this default, Unavailable.
    fn system_version(&self, _dir: &Path) -> Result<SystemVersion, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 75. Every entry of the index of `dir`'s working copy, whatever folder of it `dir` is, in the index's order, each
    /// as the system records it: its path relative to the top of the working copy, its kind from its mode, the id of
    /// the object it records and its stage (0 for a merged path, 1 to 3 for an unmerged path's base, ours and theirs),
    /// so an unmerged path gives one entry per stage it has. A partial copy's entries outside its cone are listed. A
    /// mode other than the four the system writes, or output that cannot be read whole, is Failed. A read that runs
    /// bounded. A system that cannot answer keeps this default, Unavailable. Answers Jin's runners' index listing (mode
    /// and object id per entry).
    fn index_entries(&self, _dir: &Path) -> Result<Vec<IndexEntry>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 78. The verdict the system gives `commit`'s signature, checked by the repository's own settings, with the
    /// signer and key it names (each None when it names none): good, bad, good with unknown validity, good but
    /// expired, good by an expired key, good by a revoked key, cannot check (with the system's message), or unsigned.
    /// A commit the system cannot check whose stored object holds a signature is cannot check, not unsigned; unsigned
    /// is only a commit that holds none. It answers for the stored commit. `commit` must be a full id, else Failed
    /// before anything runs; an unknown commit is Failed, and an id that is not a commit's, a tag's included, is
    /// Failed("not a commit"), since a tag's own signature is not its commit's. A read that runs bounded. A system
    /// that cannot answer keeps this default, Unavailable. Answers Tao's approvals by signature.
    fn commit_signature(&self, _dir: &Path, _commit: &Revision) -> Result<CommitSignature, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 79. Whether `dir`'s working copy leaves any tracked path out of its working tree: true when its index holds an
    /// entry marked skip-worktree (a sparse index's folder entries included), false otherwise, and false when there is
    /// no index file. This is what a sparse checkout leaves behind; the sparse-checkout setting and patterns file are
    /// not read, since both outlive turning sparse checkout off. When `dir` has its own `.git` (a folder, or a pointer
    /// file followed as question 5 follows it), its index file is read directly and nothing runs; an index the reader
    /// does not handle, and a `dir` with no `.git` of its own, are answered by one read of the system's instead.
    /// Bounded. A system that cannot answer keeps this default, Unavailable. Answers Tessera's Done 9.
    fn is_sparse(&self, _dir: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 80. Whether `dir`'s index tracks `path`, a `/`-separated path from `dir`: true when it holds `path` itself or
    /// any path under it as a folder, whole parts only (`a` matches `a` and `a/b`, never `ab`), entries left out of the
    /// working tree included. An empty path, an absolute one, or one with an empty, `.` or `..` part is Failed("not a
    /// usable path: ...") before anything runs; a path starting with `-` is taken as it is. A read that runs bounded. A
    /// system that cannot answer keeps this default, Unavailable. Answers Tessera's Done 9.
    fn tracks_path(&self, _dir: &Path, _path: &str) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 81. The ignore-rule files for `dir`'s working copy, in reading order, each with its role: a linked worktree's
    /// own exclude file, which the system does not read; the exclude file of the common dir, the one it reads (for a
    /// working copy whose `.git` is a folder, its one exclude entry); then the user's excludes file, read as question
    /// 5 reads it. The common dir is resolved from the files, `.` and `..` removed by name. Paths are given whether or
    /// not the files exist; with no `.git` of its own, `dir` gets only the excludes file. A failure to read the
    /// configuration is an Err only when no exclude entry is given. Question 5's `ignore_rule_files` is unchanged.
    /// Bounded. A system that cannot answer keeps this default, Unavailable. Answers Tessera's Done 9.
    fn ignore_rule_files_by_role(&self, _dir: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 82. What `dir`'s own `.git` entry says, read from files only, so it answers where the system fails, as in a
    /// half-removed worktree: absent (its own metadata, links not followed, reports it missing), a folder (a link to
    /// one included), linked (a file whose first line is `gitdir: ` and a target, with the admin folder and the
    /// common dir its `commondir` names, each resolved by name, neither checked to exist), or unknown (present but
    /// none of these). A system that cannot answer keeps this default, Unavailable. Answers Tessera's Done 9.
    fn worktree_link(&self, _dir: &Path) -> Result<WorktreeLink, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 83. The files under `dir` that `dir`'s own `.gitignore` files keep out, for a folder whose rules are its own,
    /// such as an outside folder holding a jj workspace that is not colocated. Only the `.gitignore` files in `dir` and
    /// its sub-folders are read, each applying to its own folder and below by git's ignore-pattern rules; no parent
    /// folder's rules, no `info/exclude`, no `core.excludesFile`, no configuration and no index are read, so a file an
    /// index tracks is listed if the rules match it. Each ignored file is relative to `dir`, sorted by bytes; a file
    /// inside an ignored folder is listed (git still reads the folder), unless it is in a nested repository; a link is
    /// listed as a file and never followed. An entry named `.git` is skipped and a sub-folder holding one is not
    /// entered, inside an ignored folder too, so none of a nested repository's files is listed; `dir` itself may hold a
    /// `.git`. An entry named `.jj` is skipped too, at any depth, whatever the rules say, so a jj workspace's store is
    /// never walked. The answer differs from git's listing only for paths under `.jj` and for a nested repository's
    /// folder entry. A `.gitignore` or folder that cannot be read is Failed naming it; `dir` missing or not a folder is
    /// Failed. It runs no git, so it takes no slot, and it takes no deadline or cancel handle of its own; as every call
    /// (spec section 11) and as `worktree_link`, a call given an already-cancelled handle or a zero deadline (through
    /// `GitVcsUnder`) answers Stopped before anything is read. A system that cannot answer keeps this default,
    /// Unavailable. Answers Jin's ccjin.
    fn folder_ignored_files(&self, _dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 84. Whether the sparse patterns of `dir`'s working copy leave `path` out: false when the last pattern that
    /// matches `path` (or, when none does, the nearest folder above it that one matches) is a positive one, true
    /// otherwise. `path` is `/`-separated from the working copy's top, which `dir` must be; one ending in `/` is asked
    /// as a folder, any other as a file; it is checked as question 80 checks it (Failed("not a usable path: ...")), a
    /// trailing `/` allowed. The patterns are `<git dir>/info/sparse-checkout`, the git dir found from `dir`'s own
    /// `.git` as question 79 finds it; cone and no-cone files are read alike, every pattern read from the top (one
    /// holding a `/` is anchored to the top, one without matches a name at any depth), and `core.sparseCheckoutCone` is
    /// not read. The answer is what the file says, whether or not sparse checkout is on; with no file there it is false
    /// for every path. A `dir` with no `.git` of its own is Failed("no .git of its own"); a file that cannot be read
    /// for another reason is Failed naming it. It runs no git, so it takes no slot, and it takes no deadline or cancel
    /// handle of its own; as every call (spec section 11) and as `worktree_link`, a call given an already-cancelled
    /// handle or a zero deadline (through `GitVcsUnder`) answers Stopped before anything is read. A system that cannot
    /// answer keeps this default, Unavailable. Answers Jin's ccjin.
    fn sparse_leaves_out(&self, _dir: &Path, _path: &str) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 86. The paths to watch so that any move of HEAD for the working copy whose top is `dir` (HEAD pointing
    /// elsewhere, or the branch it names getting a new commit) changes one of them; each exists when it is read. A
    /// changed path does not always mean HEAD moved (packed-refs changes when any ref is packed or deleted): the caller
    /// reads HEAD again to know, and asks again after any change, since the paths can change. The own git dir and the
    /// common dir come from `dir`'s `.git` as question 82 reads it; with none of its own it is Failed("no .git of its
    /// own"), and an entry of another kind Failed naming it. With the common dir's `extensions.refStorage` unset or
    /// `files`: the own HEAD, which must hold `ref:`, any run of spaces, tabs, CRs and LFs (none included) and a full
    /// ref name with no empty, `.` or `..` part and no NUL, CR or LF, or a full id (else Failed naming it); for a
    /// ref, its loose file (in the own git dir for `refs/worktree/`, `refs/bisect/` and `refs/rewritten/`, else the
    /// common dir) or, when that does not exist, the nearest folder above it that does, the ref not followed if it is
    /// itself symbolic; then the common dir's packed-refs if it exists. With `reftable`: the own git dir's
    /// `reftable/tables.list`, then a linked copy's common one, each Failed naming it when missing; any other value is
    /// Failed naming it. No path is given twice; paths are joined to `dir`, not made canonical. It runs no git, so it
    /// takes no slot, and it takes no deadline or cancel handle of its own; as every call (spec section 11) and as
    /// `worktree_link`, a call given an already-cancelled handle or a zero deadline (through `GitVcsUnder`) answers
    /// Stopped before anything is read. A system that cannot answer keeps this default, Unavailable. Answers Tessera's
    /// Done 9.
    fn head_watch_paths(&self, _dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 87. The values of `core.fileMode` and `core.symlinks` that git uses in `dir`, as `git add` there reads them:
    /// one bounded read in `dir`, `git config -z --type=bool --get-regexp ^core\.(filemode|symlinks)$`, over the
    /// configuration git reads there (system, global, the repository's, its worktree config where
    /// `extensions.worktreeConfig` is on, and includes); config injected through `GIT_CONFIG_PARAMETERS` or
    /// `GIT_CONFIG_COUNT` is not read, as the crate removes it from every git run. Where a key appears more than once,
    /// the last record decides. A key with no record gets git's default: `file_mode` true; `symlinks` true, except
    /// false on Windows, as Git for Windows defaults. Exit 1 (no key matched) is that default for both. A value git
    /// cannot read as a boolean is Failed with git's words. A `dir` inside a submodule or a nested repository answers
    /// for that repository; a `dir` in no repository answers what git uses there (system, global, defaults), Ok. As
    /// every call (spec section 11), a call given an already-cancelled handle or a zero deadline (through
    /// `GitVcsUnder`) answers Stopped. A system that cannot answer keeps this default, Unavailable. Answers Jin.
    fn file_kind_settings(&self, _dir: &Path) -> Result<FileKindSettings, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 97. The patterns in `<git dir>/info/sparse-checkout`, in file order, never sorted or merged. The git dir
    /// comes from `dir`'s own `.git` as in question 84, so a linked worktree reads its own file. No git runs for
    /// the patterns. As git does, skip a leading UTF-8 BOM, drop a CR before each line end and skip empty lines
    /// and lines starting with `#`. Drop trailing spaces unless escaped with `\`, keeping the `\`. A line of
    /// spaces thus gives an empty pattern. Keep everything else as written, including `!` and a trailing `/`.
    /// A cone file gives its full patterns too, not its folders. The file answers whether sparse checkout is on
    /// or not, as in question 84; a caller that needs to know asks question 79 too. No file gives an empty list.
    /// A `dir` with no `.git` of its own is Failed("no .git of its own").
    /// A file that cannot be read or holds a line that is not UTF-8 is Failed naming the file.
    /// `cone` is the setting, not a judgement of the file. One bounded `git config -z --type=bool --get
    /// core.sparseCheckoutCone` in `dir` takes a slot and reads the worktree config too where enabled, but not
    /// `GIT_CONFIG_PARAMETERS` or `GIT_CONFIG_COUNT`. Exit 1 (unset) means false; a value git cannot read as a
    /// boolean is Failed with git's words. Through `GitVcsUnder`, an already-cancelled handle or a zero deadline
    /// answers Stopped before anything is read. A system that cannot answer keeps this default, Unavailable.
    /// Answers Ting.
    fn sparse_patterns(&self, _dir: &Path) -> Result<SparsePatterns, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 88. Question 21's answer in every respect, except that `core.fileMode` is not pinned: the exact bytes of the
    /// tracked diff, staged or not, of the repository checked out at `dir` against its
    /// checked-out revision, or against the empty tree when it has none; empty when nothing tracked changed. Its
    /// quoting, colour, external drivers, text conversion, rename detection, path prefixes and hunk shape are pinned as
    /// question 21's are; the `core.fileMode` git uses in `dir` decides, as question 87 reads it, so where it is false
    /// a change of the executable bit alone is no change. `core.symlinks` is pinned by neither 21 nor 88. Reads the
    /// objects as stored, never as a replace ref or a graft shows them. Writes no index
    /// (`-c diff.autoRefreshIndex=false`). A folder that is no repository is Failed, never a diff against the empty
    /// tree. Up to three git runs, each bounded. A nested repository's or a submodule's own folder as `dir` gets that
    /// repository's settings. A system that cannot answer keeps this default, Unavailable. Answers Jin.
    fn uncommitted_diff_as_stored(&self, _dir: &Path) -> Result<Vec<u8>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 89. The folders under `dir` that `dir`'s own `.gitignore` files keep out, each the topmost such folder: one
    /// whose own path a pattern keeps out (a trailing `/` pattern included) and none of whose parents below `dir` is
    /// kept out, relative to `dir` and sorted by bytes; `dir` itself is never listed. It reads what question 83 reads
    /// and matches as question 83 matches. A folder kept out is listed and not entered, since nothing under it can be
    /// let back in; a sub-folder holding a `.git` entry (a folder or a file) is judged as any folder and never entered,
    /// as it is another repository; an entry named `.git` or `.jj` is skipped at any depth; a link is not a folder: it
    /// is never followed and never listed. A folder whose files alone are kept out is not listed unless a pattern keeps
    /// out the folder itself. A `.gitignore` or folder that cannot be read is Failed naming it; `dir` missing or not a
    /// folder is Failed. It runs no git, so it takes no slot, and it takes no deadline or cancel handle of its own; as
    /// question 83, a call given an already-cancelled handle or a zero deadline (through `GitVcsUnder`) answers Stopped
    /// before anything is read. A system that cannot answer keeps this default, Unavailable. Answers Jin.
    fn folder_ignored_folders(&self, _dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 92. The value git uses for `key` in `dir`, with the scope and the file it came from; None when no file sets
    /// `key`. One bounded read in `dir`, `git config --show-scope --show-origin -z --get <key>`, over the configuration
    /// git reads there (system, global, the repository's, its worktree config where `extensions.worktreeConfig` is on,
    /// and includes); config injected through `GIT_CONFIG_PARAMETERS` or `GIT_CONFIG_COUNT` is not read, as the crate
    /// removes it from every git run, and the run gives no `-c diff.autoRefreshIndex=false`, so a question for that key
    /// answers the repository's setting. A `key` that starts with `-` or holds a NUL or a line break is Failed("not a
    /// config key") before git runs. Where `key` is set more than once, the last is answered, as git uses it; an
    /// included file is named itself, with the scope of the file that includes it; the value is as written (an empty
    /// value `""`, a line break kept), not read as a boolean or a path. The origin is always absolute: where git prints
    /// it relative, it is joined to the top of `dir`'s working copy, found by one more bounded `rev-parse
    /// --show-toplevel` (without the crate's `-c`). Its exit 128 saying "must be run in a work tree" (no working tree:
    /// a bare repository's top, a `.git` folder) or "not a git repository" (`dir` in no repository) joins the origin
    /// to `dir` made absolute; any other failure of it is Failed with git's words. Exit 1 with nothing on stderr is
    /// None; exit 1 with stderr (a key git refuses) and every other failing exit are Failed with git's
    /// words, and a record the crate cannot read is Failed naming it. A `dir` in no repository answers from the system
    /// and global files, Ok; a `dir` that does not exist is NotAWorkingCopy. As every call (spec section 11), a call
    /// given an already-cancelled handle or a zero deadline (through `GitVcsUnder`) answers Stopped. A system that
    /// cannot answer keeps this default, Unavailable. Answers Wuji.
    fn config_origin(&self, _dir: &Path, _key: &str) -> Result<Option<ConfigSetting>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 93. Committed layers from the origin to `dir`'s HEAD, or Flat outside a repository.
    fn lineage(&self, _dir: &Path) -> Result<Lineage, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 93a. Use the local branches in `above`, origin first, followed by `dir`'s HEAD.
    fn lineage_along(&self, _dir: &Path, _above: &[&str]) -> Result<Lineage, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 93b. Paths to watch for changes to the lineage of `dir`.
    fn lineage_watch_paths(&self, _dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 98. The paths to watch for changes to `sparse_patterns` or `is_sparse`, whether or not `dir`'s working copy
    /// is sparse. After any change ask again for both the set and the paths: either may have changed. The own git
    /// dir and the common dir come from `dir`'s `.git` as question 82 reads it. With none of its own the answer is
    /// Failed("no .git of its own"); an unknown entry is Failed naming `dir/.git`. In order: the own git dir's
    /// `info/sparse-checkout`, or if missing its `info` folder, or if that too is missing the own git dir; its
    /// `index`, or if missing the own git dir; the common dir's `config` if present; the own git dir's
    /// `config.worktree` if present. Global and system config and files a config includes are not given. Every
    /// path exists when read (entries checked without following links). No path is given twice; paths are joined
    /// to `dir`, not made canonical. It runs no git and takes no slot. Through `GitVcsUnder` a zero deadline or an
    /// already-cancelled handle answers Stopped before anything is read. A system that cannot answer keeps this
    /// default, Unavailable. Answers Ting.
    fn sparse_watch_paths(&self, _dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
}

impl<T: Vcs + ?Sized> VcsReads for T {
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        Vcs::revision(self, dir)
    }
    fn resolve_revision(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        Vcs::resolve_revision(self, dir, name)
    }
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        Vcs::changed_between(self, dir, from, to)
    }
    fn changes(&self, dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        Vcs::changes(self, dir, since)
    }
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        Vcs::dirty_paths(self, dir)
    }
    fn tracked_changes(&self, dir: &Path) -> Result<bool, VcsError> {
        Vcs::tracked_changes(self, dir)
    }
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Vcs::files(self, dir)
    }
    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> {
        Vcs::is_ignored(self, dir, path)
    }
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        Vcs::ignored_folders(self, dir)
    }
    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Vcs::ignore_rule_files(self, dir)
    }
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        Vcs::nested_repositories(self, dir)
    }
    fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> {
        Vcs::own_repository(self, dir)
    }
    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        Vcs::untracked_folders(self, dir)
    }
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        Vcs::shared_store(self, dir)
    }
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        Vcs::sibling_working_copies(self, dir)
    }
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        Vcs::working_copy_root(self, dir)
    }
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        Vcs::revision_distance(self, dir, a, b)
    }
    fn common_ancestor(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        Vcs::common_ancestor(self, dir, name)
    }
    fn mid_rewrite(&self, dir: &Path) -> Result<bool, VcsError> {
        Vcs::mid_rewrite(self, dir)
    }
    fn uncommitted_paths(&self, dir: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        Vcs::uncommitted_paths(self, dir)
    }
    fn file_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<String>, VcsError> {
        Vcs::file_at_revision(self, dir, revision, path)
    }
    fn files_at_revision(&self, dir: &Path, revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        Vcs::files_at_revision(self, dir, revision)
    }
    fn stored_contents(&self, dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
        Vcs::stored_contents(self, dir, ids)
    }

    fn stored_contents_up_to(&self, dir: &Path, ids: &[String], max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        Vcs::stored_contents_up_to(self, dir, ids, max_bytes)
    }

    fn stored_file_size(&self, dir: &Path, revision: &Revision, path: &Path) -> Result<Option<u64>, VcsError> {
        Vcs::stored_file_size(self, dir, revision, path)
    }
    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
        Vcs::tracked_entries(self, dir)
    }
    fn file_bytes_at_revision(
        &self,
        dir: &Path,
        revision: &Revision,
        path: &str,
    ) -> Result<Option<Vec<u8>>, VcsError> {
        Vcs::file_bytes_at_revision(self, dir, revision, path)
    }
    fn added_lines(&self, dir: &Path, base: &Revision, paths: &[String]) -> Result<Vec<AddedLines>, VcsError> {
        Vcs::added_lines(self, dir, base, paths)
    }
    fn nested_repository_pins(&self, dir: &Path) -> Result<Vec<NestedPin>, VcsError> {
        Vcs::nested_repository_pins(self, dir)
    }
    fn uncommitted_diff(&self, dir: &Path) -> Result<Vec<u8>, VcsError> {
        Vcs::uncommitted_diff(self, dir)
    }
    fn untracked_entries(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Vcs::untracked_entries(self, dir)
    }
    fn working_tree_diff(&self, dir: &Path, base: &Revision) -> Result<Vec<u8>, VcsError> {
        Vcs::working_tree_diff(self, dir, base)
    }
    fn ref_value(&self, dir: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        Vcs::ref_value(self, dir, name)
    }
    fn refs_under(&self, dir: &Path, prefix: &str) -> Result<Vec<RefValue>, VcsError> {
        Vcs::refs_under(self, dir, prefix)
    }
    fn is_valid_ref_name(&self, dir: &Path, name: &str) -> Result<bool, VcsError> {
        Vcs::is_valid_ref_name(self, dir, name)
    }
    fn own_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        Vcs::own_store(self, dir)
    }
    fn checked_out(&self, dir: &Path) -> Result<CheckedOut, VcsError> {
        Vcs::checked_out(self, dir)
    }
    fn working_copy_changes(&self, dir: &Path) -> Result<WorkingCopyChanges, VcsError> {
        Vcs::working_copy_changes(self, dir)
    }
    fn partial_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Vcs::partial_paths(self, dir)
    }
    fn commit_details(&self, dir: &Path, commit: &Revision) -> Result<CommitDetails, VcsError> {
        Vcs::commit_details(self, dir, commit)
    }
    fn commits_between(&self, dir: &Path, base: &Revision, tip: &Revision) -> Result<Vec<Revision>, VcsError> {
        Vcs::commits_between(self, dir, base, tip)
    }
    fn first_parent_line(&self, dir: &Path, base: &Revision, tip: &Revision) -> Result<Vec<Revision>, VcsError> {
        Vcs::first_parent_line(self, dir, base, tip)
    }
    fn merge_base(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<Option<Revision>, VcsError> {
        Vcs::merge_base(self, dir, a, b)
    }
    fn is_ancestor(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<bool, VcsError> {
        Vcs::is_ancestor(self, dir, a, b)
    }
    fn change_identity(&self, dir: &Path, commit: &Revision) -> Result<Option<String>, VcsError> {
        Vcs::change_identity(self, dir, commit)
    }
    fn series_comparison(&self, dir: &Path, old: SeriesRange, new: SeriesRange) -> Result<String, VcsError> {
        Vcs::series_comparison(self, dir, old, new)
    }
    fn tree_entry(&self, dir: &Path, tree: &Revision, path: &Path) -> Result<Option<TreeEntry>, VcsError> {
        Vcs::tree_entry(self, dir, tree, path)
    }
    fn message_trailers(&self, dir: &Path, message: &str) -> Result<Vec<(String, String)>, VcsError> {
        Vcs::message_trailers(self, dir, message)
    }
    fn bytes_only_reached_by(&self, dir: &Path, refs: &[String]) -> Result<u64, VcsError> {
        Vcs::bytes_only_reached_by(self, dir, refs)
    }
    fn listing_size(&self, dir: &Path, listing: Listing) -> Result<u64, VcsError> {
        Vcs::listing_size(self, dir, listing)
    }
    fn can_replay(&self, dir: &Path) -> Result<bool, VcsError> {
        Vcs::can_replay(self, dir)
    }
    fn message_with_trailers(
        &self,
        dir: &Path,
        message: &str,
        trailers: &[(String, String)],
    ) -> Result<String, VcsError> {
        Vcs::message_with_trailers(self, dir, message, trailers)
    }
    fn system_version(&self, dir: &Path) -> Result<SystemVersion, VcsError> {
        Vcs::system_version(self, dir)
    }
    fn index_entries(&self, dir: &Path) -> Result<Vec<IndexEntry>, VcsError> {
        Vcs::index_entries(self, dir)
    }
    fn commit_signature(&self, dir: &Path, commit: &Revision) -> Result<CommitSignature, VcsError> {
        Vcs::commit_signature(self, dir, commit)
    }
    fn is_sparse(&self, dir: &Path) -> Result<bool, VcsError> {
        Vcs::is_sparse(self, dir)
    }
    fn tracks_path(&self, dir: &Path, path: &str) -> Result<bool, VcsError> {
        Vcs::tracks_path(self, dir, path)
    }
    fn ignore_rule_files_by_role(&self, dir: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError> {
        Vcs::ignore_rule_files_by_role(self, dir)
    }
    fn worktree_link(&self, dir: &Path) -> Result<WorktreeLink, VcsError> {
        Vcs::worktree_link(self, dir)
    }
    fn folder_ignored_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Vcs::folder_ignored_files(self, dir)
    }
    fn sparse_leaves_out(&self, dir: &Path, path: &str) -> Result<bool, VcsError> {
        Vcs::sparse_leaves_out(self, dir, path)
    }
    fn head_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Vcs::head_watch_paths(self, dir)
    }
    fn file_kind_settings(&self, dir: &Path) -> Result<FileKindSettings, VcsError> {
        Vcs::file_kind_settings(self, dir)
    }
    fn sparse_patterns(&self, dir: &Path) -> Result<SparsePatterns, VcsError> {
        Vcs::sparse_patterns(self, dir)
    }
    fn uncommitted_diff_as_stored(&self, dir: &Path) -> Result<Vec<u8>, VcsError> {
        Vcs::uncommitted_diff_as_stored(self, dir)
    }
    fn folder_ignored_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Vcs::folder_ignored_folders(self, dir)
    }
    fn config_origin(&self, dir: &Path, key: &str) -> Result<Option<ConfigSetting>, VcsError> {
        Vcs::config_origin(self, dir, key)
    }
    fn lineage(&self, dir: &Path) -> Result<Lineage, VcsError> {
        Vcs::lineage(self, dir)
    }
    fn lineage_along(&self, dir: &Path, above: &[&str]) -> Result<Lineage, VcsError> {
        Vcs::lineage_along(self, dir, above)
    }
    fn lineage_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Vcs::lineage_watch_paths(self, dir)
    }
    fn sparse_watch_paths(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Vcs::sparse_watch_paths(self, dir)
    }
}
