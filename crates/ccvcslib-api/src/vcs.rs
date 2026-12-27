//! `Vcs`: the questions Code Chi tools ask the version-control system, the union of the five capability traits
//! (`VcsReads`, `VcsWrites`, `VcsWorkingCopies`, `VcsRemotes`, `VcsHooks`), each a blanket impl over every `Vcs`.
//! Past the charter's 150 lines because the trait is one declaration holding all 108 methods; the five capability
//! traits each hold their part in their own file.

use ccvcslib_data::Lineage;
use ccvcslib_data::{AddedLines, ChangedPath, Changes, ChangesSince, NestedPin, OwnRepository, Revision, RevisionEntry};
use ccvcslib_data::{CheckedOut, CommitDetails, HookedCommit, RefValue, RevisionEntryKind, SeriesRange, WorkingCopyChanges};
use ccvcslib_data::{HooksFolder, IndexEntry, Listing, SiblingWorkingCopy, TrackedEntry, TreeEntry, UncommittedPath, VcsError};
use ccvcslib_data::{MoveRefsOutcome, OperationLabel, Person, RefMove, WorkingCopyFiles};
use ccvcslib_data::{IndexTreeOutcome, MergeOutcome, MoveOutcome, ReplayOutcome, TreeWithPathsOutcome};
use ccvcslib_data::{CommitSignature, Exclude, FetchOutcome, PushOutcome, PushReport, RefPush, SystemVersion, TreeEntryAt};
use ccvcslib_data::{ConfigSetting, FileKindSettings, IgnoreRuleFile, SignedCommitOutcome, SignedHookedCommit, SparsePatterns, WorktreeLink};
use std::path::{Path, PathBuf};

/// The questions of R-24.5 / S-98: eight questions plus questions 9 to 28, 16 and 26 left out (the untracked files
/// over the whole working copy are `files`' untracked entries asked at its top; 26's untracked listing is question
/// 27's, `untracked_entries`); a question may have more than one method. Then questions 29 and 30, and the questions
/// Code Chi Wuji asks (docs/spec/SPEC-wuji-questions.md): 31 to 37 and 39 to 51 (38 is a field of question 7's
/// answer), the ref writes 52 and 53, the commit object write 54, the tree writes 55 to 59, the
/// trailer formatting 60, the working-copy writes 61 to 67, and the remote writes 68, 69 and 69a and packing 70, and
/// the system's version 71; 72 and 73 are the operation label that 52, 53 and 69 take (a type, no method); 74,
/// `commit_with_hooks`; 75, `index_entries`; the object writes 76, `write_blob`, and 77, `tree_of_entries`; 78,
/// `commit_signature`; the questions Tessera asks, 79 to 82: `is_sparse`, `tracks_path`,
/// `ignore_rule_files_by_role` and `worktree_link`; and the questions Jin asks, 83 and 84, and 85 with Mortar: `folder_ignored_files`,
/// `sparse_leaves_out` and `sparse_off`; and the question Tessera asks for its watcher, 86, `head_watch_paths`; and the
/// question Jin asks for file kinds, 87, `file_kind_settings`; and the question Jin asks for its key, 88,
/// `uncommitted_diff_as_stored`; and the question Jin asks for ignored folders, 89, `folder_ignored_folders`; and the
/// questions Wuji asks for signed commits, 90, `commit_tree_signed_if_configured`, and 91,
/// `commit_with_hooks_signed_if_configured`; and the question Wuji asks for a setting's scope and file, 92,
/// `config_origin`; and Ting's 93, `lineage`, 93a, `lineage_along`, and 93b, `lineage_watch_paths`.
/// Every method but `message_trailers` and `message_with_trailers` (which read no repository) runs in `dir` as given (no walk up to the nearest existing folder; `uncommitted_paths` gives its
/// paths relative to the root of `dir`'s working copy) and returns paths as the version-control system prints them,
/// not canonicalized (`working_copy_root`, `shared_store` and `own_store` strip exactly one trailing line feed; `shared_store`'s answer is joined onto `dir`):
/// callers keep their own walk-up and canonical step. A method's doc may name the callers that ask its question, and names
/// the fork code it reproduces, where there is one (paths from the repository root; `fork :N` is 4fdda779 src/extraction/index.ts:N;
/// `blast/diff.ts`, `orphans/index.ts` and `shared/git.ts` are under 4fdda779 src/extensions/queries/).
// Each method's doc opens with its question's number ("6. ..."), which markdown reads as a list item and the lint
// then wants the doc's later lines indented under it; the number is the method's question, not a list.
#[allow(clippy::doc_lazy_continuation)]
pub trait Vcs {
    /// 1. The revision checked out in `dir`'s working copy; an empty answer is Failed.
    /// Tensile's cli asks it for a run's commit and its build id; the fork's `getGitHeadSha` (fork :1657).
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError>;

    /// 1. The revision a user-given `name` refers to; None when it names none, and None without running anything
    /// for a name beginning with `-`. A system that cannot answer keeps this default, Unavailable. Tensile's
    /// runners, receipts and cli ask it for the commit a name refers to (S-121). The fork's `refExists` (blast/diff.ts:142-145).
    fn resolve_revision(&self, _dir: &Path, _name: &str) -> Result<Option<Revision>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 2. The paths (relative to the working copy's root) that differ between `from` and `to`, which must be
    /// object ids (Failed otherwise, before anything runs). No Tensile call site today (R-24.5 names the question).
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError>;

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
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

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
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError>;

    /// 5. Whether the working copy `dir` is in ignores `path`; a relative `path` is taken relative to `dir`.
    /// The fork's `isIgnoredByEnclosingRepo` (fork :1484-1495).
    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError>;

    /// 5. The entries the working copy ignores under `dir`, relative to `dir`, the whole-`dir` entry left out: a folder
    /// ignored as a whole is one entry ending in `/`; a folder holding only ignored files is listed as `sub/` and again
    /// with its files (`sub/y.log`); an ignored file in any other folder is listed by itself. The fork's
    /// `listIgnoredDirs` and `listGitIgnoredDirectories` (fork :870-881, :605-630; the latter names its root a second
    /// time, the folder the call already runs in). Callers keep their own filtering.
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 5. The ignore-rule files the fork reads for `dir`'s working copy, in reading order: first the exclude file in
    /// the store `dir`'s own store entry names (for a linked worktree that is its per-worktree folder, which git
    /// itself does not read; git reads the common store's; S-103), returned whether or not it exists, then the file
    /// the user configured outside it, a leading `~` expanded with `HOME` (on Windows, `USERPROFILE` when `HOME` is
    /// unset; with no home set, `~` stays as written); empty when neither file applies. A failure to read the configuration is
    /// an Err only when there is no exclude file to return. The caller
    /// keeps the exists check and the reading; the fork's `readGitExcludeExtraPatterns` and `expandUserPath` (fork :567-594, :554-558).
    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError>;

    /// 6. The nested repositories `dir`'s working copy tracks by revision, in listing order.
    /// The fork's `discoverEmbeddedRepoRoots` gitlink pass (fork :1196-1212).
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 6. Whether the folder holds a repository of its own, read from the folder's own entry alone: none, one of its
    /// own (distinct code to index), or another working copy of a repository stored elsewhere. A system that cannot
    /// read a folder's own entry keeps this default, Unavailable (S-106). The fork's `classifyGitDir` (fork :903-924).
    fn own_repository(&self, _dir: &Path) -> Result<OwnRepository, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 6. The untracked, not-ignored entries under `dir`, relative to `dir`, the whole-`dir` entry left out: a wholly
    /// untracked folder is one entry ending in `/`. The fork's `discoverEmbeddedRepoRoots`
    /// untracked pass (fork :1179-1190); the caller keeps its `/`-ending and defaults filter.
    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError>;

    /// 7. The store `dir`'s working copy shares with its siblings, joined onto `dir` when git prints it relative (an
    /// absolute one as it is), not canonicalized; NotAWorkingCopy outside one; Failed when the answer is not valid
    /// UTF-8, since such a path cannot be given back faithfully. The
    /// fork's `gitCommonDirAsync` (src/extensions/host/worktree-lifecycle/git.ts:204-207).
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError>;

    /// 7. Every working copy sharing `dir`'s store, with the revision each has checked out and (question 38) the
    /// branch, a full ref, None when detached or bare.
    /// The fork's `listGitWorktrees`
    /// (src/extensions/host/worktree-lifecycle/git.ts:228-231).
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError>;

    /// 8. The root of the working copy `dir` is in, as git prints it less exactly one trailing line feed (not joined
    /// onto `dir`); Failed when the answer is not valid UTF-8, since such a path cannot be given back faithfully.
    /// Tensile's cli and runners ask it for the top of the working copy they work in; the fork's `gitWorktreeRootAsync`
    /// (src/extensions/host/worktree-lifecycle/git.ts:193-196) and `getGitVisibleFiles` (fork :1536).
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError>;

    /// 9. How many revisions are on either side of `a` and `b` (their symmetric difference); both must be revision
    /// ids (Failed otherwise, before anything runs). The fork's `commitDistance` (src/extensions/host/worktree-lifecycle/git.ts:257-261).
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError>;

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
    /// object is Failed, and so is one absent from a partial clone, which is not fetched. No time limit: how many bytes
    /// it reads is the caller's. A system that cannot answer keeps this default, Unavailable. Answers what Tensile's
    /// receipts ask git for stored objects' bytes.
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

    /// 19. Makes a new working copy of `dir`'s repository at `into`, which must not exist (its parent must),
    /// sharing `dir`'s stored objects instead of copying them, with `revision` checked out and not on any branch:
    /// the revision's tracked files and nothing else, nested repositories not filled in. `revision` must be an
    /// object id (Failed otherwise, before anything runs); Failed with the system's words when it cannot make the
    /// copy. The copy's files are the committed bytes, not converted by the user's `core.autocrlf`; the repository's
    /// own `eol` and `text` attributes still apply. Runs with no time limit: a copy of a working copy takes as long
    /// as the repository needs. A system that cannot answer keeps this default, Unavailable. Answers what Tensile's
    /// runners ask git when they make a scratch checkout.
    fn make_working_copy_at(&self, _dir: &Path, _revision: &Revision, _into: &Path) -> Result<(), VcsError> {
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

    /// 22. Makes an empty repository in the existing folder `dir`. Runs with no time limit: a write of a working copy
    /// takes as long as the repository needs. A system that cannot answer keeps this default, Unavailable. Answers
    /// what Tensile's runners ask git when they make a sealed copy and each of its submodules.
    fn make_repository(&self, _dir: &Path) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 23. Records in `dir`'s index a nested repository at `path` (relative to `dir`, not empty) pinned at
    /// `revision`, which must be an object id, without needing its folder; Failed before anything runs otherwise.
    /// Runs with no time limit: a write of a working copy takes as long as the repository needs. A system that
    /// cannot answer keeps this default, Unavailable. Answers what Tensile's runners ask git when they record a
    /// submodule in a sealed copy.
    fn record_nested_repository(&self, _dir: &Path, _path: &str, _revision: &Revision) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 24. Adds each of `paths` (relative to `dir`) to the index as a literal name, ignore rules overridden, then
    /// records it there with the mode of its kind (File 100644, ExecutableFile 100755, Link 120000, NestedRepository
    /// 160000), whatever the system's settings for exec bits and links (git's `core.fileMode`, `core.symlinks`) made
    /// the add record: on a file system that cannot show the kind, the caller says it. A Link's file is a real link or
    /// a plain file holding the target; both give the same stored contents. No paths is Ok without running anything; a
    /// path holding NUL, then a path whose kind is Folder (a folder is not recorded with a mode), is Failed before
    /// anything runs; Failed, with no path recorded with its kind, when a path is not in the index after the add, or
    /// when the index holds a nested repository there and the kind is not NestedRepository, or the kind is
    /// NestedRepository and the index holds none: the add has already run, so every path stays in the index as `git
    /// add` recorded it. Its prefix read is bounded (10 s stuck, 60 s in all); its add,
    /// listing and index write run with no time limit: a write of a working copy takes as long as the repository
    /// needs. A system that cannot answer keeps this default, Unavailable.
    fn track_paths_with_kinds(&self, _dir: &Path, _paths: &[(String, RevisionEntryKind)]) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 25. Makes a new repository at `into`, which must not exist (its parent must), with its own copy of the stored
    /// objects of `dir`'s repository, so nothing done in `into` reaches `dir`, and `revision` checked out and not on
    /// any branch. Refused before anything runs as `make_working_copy_at` refuses; Failed with the system's words when
    /// it cannot make the copy. Runs with no time limit: a copy of a working copy takes as long as the repository
    /// needs. A system that cannot answer keeps this default, Unavailable. Answers what Tensile's runners ask git
    /// when they copy a submodule.
    fn copy_repository_at(&self, _dir: &Path, _revision: &Revision, _into: &Path) -> Result<(), VcsError> {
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

    /// 29. Stages every new, changed and deleted file under `dir`, leaving out what the ignore rules exclude. Runs
    /// with no time limit: a write. A system that cannot answer keeps this default, Unavailable. Answers what Tao's cli
    /// asks when it records a baseline.
    fn stage_all(&self, _dir: &Path) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 30. Commits what `dir`'s index holds, with `name` and `email` as author and committer and `message` as the
    /// message, signing nothing and allowing a commit with no change; answers the new commit. No hook runs, whatever
    /// hooks path the repository or the user's config sets; a commit with the repository's hooks asks
    /// `commit_with_hooks`. Refused before anything runs (Failed) for an empty name or email, one with a line break
    /// or NUL, or a message with NUL. A system refusal is Failed carrying its output and exit code. Runs with no time
    /// limit: a write. A system that cannot answer keeps this default, Unavailable. Answers what Tao's cli asks when it
    /// records a baseline.
    fn commit_index(&self, _dir: &Path, _name: &str, _email: &str, _message: &str) -> Result<Revision, VcsError> {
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

    /// 47. The absolute folder the system runs `dir`'s repository's hooks from (the shared store's `hooks` unless
    /// `core.hooksPath` sets one; a relative value resolved against the working copy's top, in a bare repository
    /// against its store), and the `core.hooksPath` value as written (None when unset), for a caller that refuses a
    /// relative one; the refusal stays the caller's. A system that cannot answer keeps this default, Unavailable.
    fn hooks_folder(&self, _dir: &Path) -> Result<HooksFolder, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 48. The trailers of `message`, in order, each a key and its value, folded values unfolded, by the system's
    /// rules, except that a `---` line does not end the message. Reads no repository and no configuration file at
    /// all (system, user or repository), so no one's trailer settings change the answer; `dir` is not used. A system
    /// that cannot answer keeps this default, Unavailable.
    fn message_trailers(&self, _dir: &Path, _message: &str) -> Result<Vec<(String, String)>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 49. The refs the remote `remote` has that match `patterns` (every ref, `HEAD` included, for none), in the
    /// system's order, each name as the system prints it, an annotated tag's own id unpeeled (no peeled lines). An
    /// unknown remote is the system's own failure, Failed with its exit code (git: 128); a remote name that is empty,
    /// starts with `-` or holds a NUL, and a pattern starting with `-`, are Failed before anything runs. A network
    /// call: runs with no time limit. A system that cannot answer keeps this default, Unavailable.
    fn remote_refs(&self, _dir: &Path, _remote: &str, _patterns: &[String]) -> Result<Vec<RefValue>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 49. The URLs the system would push the configured remote `remote` to, as it resolves them; a remote with no
    /// url answers its own name, so a configured remote never answers an empty list. A remote that is not configured
    /// is Failed with code 2; a remote name that is empty, starts with `-` or holds a NUL is Failed before anything
    /// runs. A system that cannot answer keeps this default, Unavailable.
    fn remote_push_urls(&self, _dir: &Path, _remote: &str) -> Result<Vec<String>, VcsError> {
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

    /// 52. Moves every ref of `moves` from its expected value to its new one (deleting it for no new one) in one
    /// transaction: all move or none does. Moved, or Stale naming the first ref, in the order given, not at its
    /// expected value, with nothing moved; when the system refuses and every ref is at its expected value (a held
    /// lock, a hook refusing), Failed with the system's message and exit code, never Stale. No moves is Moved without
    /// running anything, whatever the label. A name not starting with `refs/` is Failed("not a full ref name"), an id
    /// not 40 or 64 hex digits Failed("not a revision id"), and a name holding a NUL or line break, a name given twice
    /// or a ref that must not exist with no new id is Failed, all before anything runs. The system's own hooks run;
    /// `label`, when given, is set on the run for them to read, and one that is not allowed is Failed("label not
    /// allowed") before anything runs, when there is a move to run; with no moves the label is not read. A system
    /// that cannot answer keeps this default, Unavailable.
    fn move_refs(
        &self,
        _dir: &Path,
        _moves: &[RefMove],
        _label: Option<&OperationLabel>,
    ) -> Result<MoveRefsOutcome, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 53. Points `dir`'s working copy's HEAD at the existing full ref `branch`; files and index untouched. A `branch`
    /// not starting with `refs/` is Failed("not a full ref name"), one holding a NUL or line break is Failed, and one
    /// that does not exist is Failed, all before anything moves. `label`, when given, is set on the run for the hooks
    /// to read, and one that is not allowed is Failed("label not allowed") before anything runs. A system that cannot
    /// answer keeps this default, Unavailable.
    fn put_on_branch(&self, _dir: &Path, _branch: &str, _label: Option<&OperationLabel>) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 54. Writes the commit of `tree` with `parents` in order and `message` exactly as given, and answers its id; no
    /// hook runs, no ref moves, and the index is untouched. A given `author` or `committer` is recorded as given, its
    /// date included, so a person passed back as question 39 read it keeps the id; an absent one is the system's
    /// configured identity and the current date, each decided on its own. Nothing is signed. A tree or parent not 40
    /// or 64 hex digits is Failed("not a revision id"); a name or email holding `<`, `>`, a line break or NUL, a date
    /// holding a line break or NUL, and a message holding NUL are Failed, all before anything runs. A system that
    /// cannot answer keeps this default, Unavailable.
    fn commit_tree(
        &self,
        _dir: &Path,
        _tree: &Revision,
        _parents: &[Revision],
        _message: &str,
        _author: Option<Person>,
        _committer: Option<Person>,
    ) -> Result<Revision, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 90. Question 54's commit of the same arguments, signed exactly when the system's configuration says commits
    /// are signed (git's `commit.gpgsign`, read as `git commit` reads it). Refused as question 54 is before anything
    /// runs; a configured value the system cannot read as a boolean is Failed with its words and nothing is written.
    /// Not signing is question 54's commit, `Committed { signed: false }`. Signing makes question 54's commit first,
    /// so its refusals and failures answer as question 54's do (that commit is left unreferenced), then the same
    /// commit signed with the configured key, format and program (the crate names none), `Committed { signed: true }`
    /// with the signed commit's id; a signer that fails is `SigningFailed` with its words. The signing run never waits
    /// on a person at a terminal: a key that needs a passphrase typed fails at once, one an agent holds signs. It is
    /// never taken as stuck; at the total limit it is stopped with its signer and the answer is Unavailable. A system
    /// that cannot answer keeps this default, Unavailable.
    fn commit_tree_signed_if_configured(
        &self,
        _dir: &Path,
        _tree: &Revision,
        _parents: &[Revision],
        _message: &str,
        _author: Option<Person>,
        _committer: Option<Person>,
    ) -> Result<SignedCommitOutcome, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 55. Merges `theirs` into `ours` and writes the merged tree, Clean or Conflicted naming each conflicted path
    /// (which may be absent from the tree); merge attributes are read from `attributes_from`, and without `base` the
    /// system's own merge base is used. Objects only: no ref moves and the working copy's index and files are
    /// untouched. A revision not 40 or 64 hex digits is Failed("not a revision id") before anything runs. A system
    /// that cannot answer keeps this default, Unavailable.
    fn merge_trees(
        &self,
        _dir: &Path,
        _ours: &Revision,
        _theirs: &Revision,
        _base: Option<Revision>,
        _attributes_from: &Revision,
    ) -> Result<MergeOutcome, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 56. Replays the commits of `base..tip_ref` onto `onto`, merge attributes read from `attributes_from`, writing
    /// the commits and moving no ref: Moves, the ref moves ready for question 52, or Conflicted. A revision not 40 or
    /// 64 hex digits is Failed("not a revision id") and a `tip_ref` not starting with `refs/` Failed("not a full ref
    /// name"), before anything runs; a system with no replay is Failed. A system that cannot answer keeps this
    /// default, Unavailable.
    fn replay_onto(
        &self,
        _dir: &Path,
        _base: &Revision,
        _tip_ref: &str,
        _onto: &Revision,
        _attributes_from: &Revision,
    ) -> Result<ReplayOutcome, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 56. Whether this system can answer `replay_onto`. A system that cannot answer keeps this default, Unavailable.
    fn can_replay(&self, _dir: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 57. Every file `dir`'s working copy holds that the system does not ignore (tracked files, and untracked files
    /// not ignored) written as a tree, starting from `base`. In a partial copy, an entry of `base` outside the cone
    /// that is absent from disk keeps `base`'s value, never taken as deleted, a file on disk outside the cone (new, or
    /// written over such an entry) is taken as any other, and no path outside the cone makes the reply Failed. The
    /// `excludes` are left out while the files are taken: nothing under an excluded path is read from disk, every
    /// entry `base` holds under an excluded folder stays as `base` has it, and a Path leaves out only its own path, so
    /// `base`'s entries under a folder it replaced go, except, in a partial copy, an entry outside the cone, which keeps
    /// `base`'s value as above. The index and files are untouched. A `base` not 40
    /// or 64 hex digits is Failed("not a revision id"); each exclude is literal (no character a pattern, `*`, `?`, `[`
    /// and `\` included); one that is empty, has an empty, `.` or `..` part, a leading or trailing `/` or a NUL, or on
    /// Windows holds a `\`, is Failed("not a usable exclude: ..."), and one starting with `-` is taken as it is; a
    /// `dir` that is not the top of its working copy is Failed("not the top of a working copy"); all before anything
    /// is written.
    /// A system that cannot answer keeps this default, Unavailable.
    fn files_as_tree(&self, _dir: &Path, _base: &Revision, _excludes: &[Exclude]) -> Result<Revision, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 58. `dir`'s working copy's index written as one tree, Tree, or Unmerged naming its unmerged paths (from the top
    /// of the working copy) when it cannot be one; the work is done on a copy, so the real index is not changed. A
    /// working copy with no index file answers the empty tree. A system that cannot answer keeps this default,
    /// Unavailable.
    fn index_as_tree(&self, _dir: &Path) -> Result<IndexTreeOutcome, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 59. `base`'s tree with each of `paths` taking its entry from `from`, a path `from` lacks removed, written as
    /// Tree; no `paths` answers `base`'s tree. Refused, with nothing written, for the first path that is unusable
    /// (empty or holding a NUL) or not as a tree stores it, else the first overlapping another, else the first that is
    /// a folder in `from`, else the first absent from `from` and a folder in `base`; a path starting with `-` is taken
    /// as it is. A `base` or `from` not 40 or 64 hex digits is Failed("not a revision id") before anything runs. Works
    /// on a temporary index removed on every return; the working copy's index and files are untouched. A system that
    /// cannot answer keeps this default, Unavailable.
    fn tree_with_paths(
        &self,
        _dir: &Path,
        _base: &Revision,
        _from: &Revision,
        _paths: &[String],
    ) -> Result<TreeWithPathsOutcome, VcsError> {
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

    /// 61. Sets `dir`'s working copy's index to `tree`, its files untouched; a partial copy keeps its skip-worktree
    /// bits, and a repeat is safe. Local edits to the files never stop it, and an unmerged index is set to `tree` too.
    /// A `tree` not 40 or 64 hex digits is Failed("not a revision id") before anything runs, and one that is not a
    /// tree's id Failed ("not a tree id" for another object, git's words for an unknown id) before anything is written.
    /// A system that cannot answer keeps this default, Unavailable.
    fn set_index(&self, _dir: &Path, _tree: &Revision) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 62. Moves `dir`'s working copy's index and files from tree `from` to tree `to`, keeping local edits to paths
    /// the move leaves alone: Moved, or Refused naming every path in the way (from the top of the working copy) with
    /// nothing changed. HEAD never moves. A `from` or `to` not 40 or 64 hex digits is Failed("not a revision id")
    /// before anything runs, and one that is not a tree's id Failed ("not a tree id" for another object, git's words
    /// for an unknown id) before anything is written. A system that cannot answer keeps this default, Unavailable.
    fn move_working_copy(&self, _dir: &Path, _from: &Revision, _to: &Revision) -> Result<MoveOutcome, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 63. Writes each of `paths` from `tree` into `dir`'s working copy's index and files, over local edits, and
    /// removes no file; a path `tree` lacks is Failed `not in tree: <path>` before anything is written. A path that is
    /// empty or holds NUL is Failed before anything runs (it is refused first); then a `tree` not 40 or 64 hex digits
    /// is Failed("not a revision id") before anything runs, and one that is not a tree's id Failed ("not a tree id"
    /// for another object, git's words for an unknown id) before anything is written. A path starting with `-` is
    /// written as it is. In a partial clone the blobs of `paths` the store lacks are first found with lazy fetch off
    /// (so on git 2.44 and later finding them fetches nothing; older git ignores it) and, when any are, fetched from
    /// the promisor remote in a run of their own, moving no ref and writing no FETCH_HEAD; a failed fetch is Failed
    /// with git's stderr, and nothing is written. A system that cannot answer keeps this default, Unavailable.
    fn write_paths_from(&self, _dir: &Path, _tree: &Revision, _paths: &[String]) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 64. Makes a new working copy of `dir`'s repository at `into` (which must not exist; its parent must) at
    /// `revision`, on a new branch `branch` (a full ref under `refs/heads/`) or detached, with no files written so
    /// its paths can be chosen first (66). A `revision` not 40 or 64 hex digits is Failed("not a revision id"), a
    /// `branch` not a full ref name Failed("not a full ref name") and one outside `refs/heads/`, or with an empty
    /// short name or one starting with `-`, Failed("not a branch ref"), an existing `into` Failed("into already
    /// exists"), a missing parent Failed("into's parent does not exist") and an `into` that is not UTF-8 Failed, all
    /// before anything runs. A system that cannot answer keeps this default, Unavailable.
    fn make_empty_working_copy(
        &self,
        _dir: &Path,
        _into: &Path,
        _revision: &Revision,
        _branch: Option<&str>,
    ) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 65. Writes every file of the revision checked out in `dir`'s working copy, whatever its partial settings,
    /// which stay as they are, and sets the index to that revision with the stat data of the files written, so
    /// no tracked file shows as changed to `git status` or `git diff-files`, with no refresh; untracked files are left
    /// as they are. Nothing is refused before it runs. A system that cannot answer keeps
    /// this default, Unavailable.
    fn fill_working_copy(&self, _dir: &Path) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 66. Sets the folders `dir`'s partial working copy holds to `paths` (cone mode; no paths leaves only the
    /// top-level files) and writes them. A path that is empty, holds a line break or NUL, or starts with `-` is
    /// Failed naming it before anything runs. A system that cannot answer keeps this default, Unavailable.
    fn choose_paths(&self, _dir: &Path, _paths: &[String]) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 66. Adds `paths` to the folders `dir`'s partial working copy holds and writes them; a copy that is not
    /// partial is the system's refusal, Failed. A path that is empty, holds a line break or NUL, or starts with `-`
    /// is Failed naming it before anything runs. A system that cannot answer keeps this default, Unavailable.
    fn add_paths(&self, _dir: &Path, _paths: &[String]) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 67. Removes the working copy `copy` of `dir`'s repository and its folder; one with changes is the system's
    /// refusal, Failed with nothing removed, unless `even_with_changes`. A `copy` that cannot be made an absolute
    /// path, or is not UTF-8, is Failed before anything runs. A system that cannot answer keeps this default, Unavailable.
    fn remove_working_copy(&self, _dir: &Path, _copy: &Path, _even_with_changes: bool) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 68. Sets the full ref `local_ref` to the id the remote `remote` has for its full ref `remote_ref`, forced,
    /// writing no other ref: Fetched, or MissingSource when the remote has no such ref, with `local_ref` untouched.
    /// An unknown remote, and a fetch into the branch checked out in a working copy, are the system's own refusal,
    /// Failed with its exit code. A remote name that is empty, starts with `-` or holds a NUL is Failed("not a usable
    /// remote name"), a ref not starting with `refs/` Failed("not a full ref name"), and a ref holding a NUL, a line
    /// break, `:`, `*` or `^` Failed, all before anything runs. A network call: runs with no time limit. A system
    /// that cannot answer keeps this default, Unavailable.
    fn fetch_ref(
        &self,
        _dir: &Path,
        _remote: &str,
        _remote_ref: &str,
        _local_ref: &str,
    ) -> Result<FetchOutcome, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 69. Sets or deletes each ref of `pushes` on the remote `remote` in one push, each only if it passes its check,
    /// and answers one outcome per push, in order: Pushed, UpToDate, or Refused with why. Given a configured
    /// remote's name, the system also moves or deletes the local remote-tracking ref the remote's fetch refspec maps a
    /// pushed ref to; given a URL or a path, nothing is promised about tracking refs. A push the system refuses before
    /// sending anything (a local pre-push hook) is Failed with its message and exit code. No pushes
    /// is an empty answer without checking or running anything, whatever the remote and the label. A remote name that
    /// is empty, starts with `-` or holds a NUL is Failed("not a usable remote name"), a ref not starting with `refs/`
    /// Failed("not a full ref name"), an id not 40 or 64 hex digits Failed("not a revision id"), a ref holding a NUL,
    /// a line break, `:`, `*` or `^`, or given twice, is Failed, and a delete not under At is Failed("a
    /// delete needs At: <ref>"), all before anything runs. The system's own hooks run; `label`, when
    /// given, is set on the run for them to read, and one that is not allowed is Failed("label not allowed") before
    /// anything runs, when there is a push to run. A network call: runs with no time limit. A system that cannot
    /// answer keeps this default, Unavailable.
    fn push_refs(
        &self,
        _dir: &Path,
        _remote: &str,
        _pushes: &[RefPush],
        _label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 69a. As 69, but all or none: one push that either sets or deletes every ref of `pushes` on the remote
    /// `remote`, or changes none of them, and answers one outcome per push, in order: Pushed, UpToDate, or Refused
    /// with why. When any push is refused, the remote keeps every ref as it was, and each push the system did not
    /// refuse for its own reason is Refused(Other("atomic push failed")); a push whose ref already holds the pushed id
    /// is UpToDate, as the system prints it. A remote that cannot push all or none is
    /// Failed with its message and exit code, and nothing is pushed ref by ref. Given a configured remote's name, the
    /// system also moves or deletes the local remote-tracking ref the remote's fetch refspec maps a pushed ref to;
    /// given a URL or a path, nothing is promised about tracking refs. A push the system refuses before
    /// sending anything (a local pre-push hook) is Failed with its message and exit code. No pushes is an empty answer
    /// without checking or running anything, whatever the remote and the label. The same checks as 69 come before
    /// anything runs: a remote name that is empty, starts with `-` or holds a NUL is Failed("not a usable remote
    /// name"), a ref not starting with `refs/` Failed("not a full ref name"), an id not 40 or 64 hex digits
    /// Failed("not a revision id"), a ref holding a NUL, a line break, `:`, `*` or `^`, or given twice, is Failed, and
    /// a delete not under At is Failed("a delete needs At: <ref>"). The system's own hooks run; `label`, when given, is
    /// set on the run for them to read (`None` sets nothing and removes nothing), and one that is not allowed is
    /// Failed("label not allowed") before anything runs, when there is a push to run. A network call: runs with no
    /// time limit. A system that cannot answer keeps this default, Unavailable.
    fn push_refs_atomic(
        &self,
        _dir: &Path,
        _remote: &str,
        _pushes: &[RefPush],
        _label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn push_refs_with_messages(
        &self,
        _dir: &Path,
        _remote: &str,
        _pushes: &[RefPush],
        _label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn push_refs_atomic_with_messages(
        &self,
        _dir: &Path,
        _remote: &str,
        _pushes: &[RefPush],
        _label: Option<&OperationLabel>,
    ) -> Result<PushReport, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 70. Packs the stored objects of `dir`'s repository with the system's own garbage-collecting maintenance; Ok
    /// also when another maintenance run holds its lock, which the system skips quietly. Runs with no time limit. A
    /// system that cannot answer keeps this default, Unavailable.
    fn pack_store(&self, _dir: &Path) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 71. The version the system reports, asked in `dir`: `found` as reported, vendor suffixes kept, and
    /// `meets_write_floor`, whether it is at least 2.46.0, the write floor, with the suffixes ignored. A version that
    /// cannot be read is Failed. Bounded. A system that cannot answer keeps this default, Unavailable.
    fn system_version(&self, _dir: &Path) -> Result<SystemVersion, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 74. The commit question 54 makes of the same arguments, made only once the repository's pre-commit and
    /// commit-msg hooks have run on it and neither refused: `Committed` with the new commit and its message as
    /// commit-msg left it, byte for byte, or `Refused` naming the hook, its exit code and its output, with nothing
    /// committed (after pre-commit refuses, commit-msg does not run). The hooks run as the system finds them, against a
    /// private index holding `tree` (in a partial copy, the paths outside it marked as such) with the message in a file
    /// of its own, both removed on every return. The commit holds the private index as the hooks left it: a hook's
    /// staging is in it, a file edit it does not stage is not; a private index left unmerged is Failed. Moves no ref,
    /// writes no index and no file of `dir`'s, and runs no other hook. Question 54's refusals come before anything
    /// runs; a message the hook leaves unreadable, not UTF-8 or holding NUL, and a hook run with no exit code, are
    /// Failed. The hook runs have no time limit; the write-tree and the commit are bounded. A system that cannot answer
    /// keeps this default, Unavailable.
    fn commit_with_hooks(
        &self,
        _dir: &Path,
        _tree: &Revision,
        _parents: &[Revision],
        _message: &str,
        _author: Option<Person>,
        _committer: Option<Person>,
    ) -> Result<HookedCommit, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 91. Question 74's commit of the same arguments, in every step and every rule, signed exactly as question 90
    /// signs. Refused as question 54 is before anything runs; then the configuration read of question 90, before the
    /// private index is set, so a configured value the system cannot read as a boolean is Failed with its words before
    /// any hook runs. A hook's refusal is `Refused` as in question 74, and no signing run starts. Once the hooks pass,
    /// the commit of the tree and message they left is question 90's: `Committed` with the new commit, its message as
    /// commit-msg left it, byte for byte, and whether it was signed; a signer that fails is `SigningFailed` with its
    /// words, no signed commit exists, the unsigned commit is left unreferenced and the hooks have run. The signing run
    /// never waits on a person at a terminal and is never taken as stuck; at the total limit it is stopped with its
    /// signer and the answer is Unavailable. A system that cannot answer keeps this default, Unavailable.
    fn commit_with_hooks_signed_if_configured(
        &self,
        _dir: &Path,
        _tree: &Revision,
        _parents: &[Revision],
        _message: &str,
        _author: Option<Person>,
        _committer: Option<Person>,
    ) -> Result<SignedHookedCommit, VcsError> {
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

    /// 76. Stores `bytes` as a blob in `dir`'s repository, exactly as given, with no filter, attribute or line-ending
    /// conversion, and answers its id; empty bytes store the empty blob. Writes only the object: no ref or index moves.
    /// Nothing is refused before anything runs. Bounded. A system that cannot answer keeps this default, Unavailable.
    fn write_blob(&self, _dir: &Path, _bytes: &[u8]) -> Result<Revision, VcsError> {
        Err(VcsError::Unavailable)
    }

    /// 77. Writes the tree holding exactly `entries`, folders made from their paths' parts, and answers its id; no
    /// entries answer the empty tree. Failed("not a usable entry: ...") before anything runs for a path that is empty,
    /// holds a NUL, has a leading or trailing `/` or an empty, `.` or `..` part, is given twice, or is a folder of
    /// another entry's path; and for a `Folder` kind. An id not 40 or 64 hex digits is Failed("not a revision id")
    /// before anything runs. A path starting with `-` is taken as it is. An id the store lacks is the system's own refusal, Failed with its exit code. Works on a
    /// temporary index removed on every return; the working copy's index is not touched. Bounded. A system that cannot
    /// answer keeps this default, Unavailable.
    fn tree_of_entries(&self, _dir: &Path, _entries: &[TreeEntryAt]) -> Result<Revision, VcsError> {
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

    /// 85. Makes `dir`'s working copy whole and turns its partial checkout off: every file the partial patterns left
    /// out is written, no path stays left out, and a local edit, a deleted file and an untracked file are kept. A copy
    /// already whole is left as it is; one with no index file yet, as question 64 leaves one, is filled whole (as
    /// question 65 does) and then turned off; the fill becomes the index only once every file is written, so a call
    /// stopped during it leaves no index and the next call fills again. A repeat after a stopped call finishes the
    /// work. Nothing is refused before it runs. A system that cannot answer keeps this default, Unavailable.
    fn sparse_off(&self, _dir: &Path) -> Result<(), VcsError> {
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
