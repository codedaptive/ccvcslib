//! `VcsWrites`: the writes of `Vcs` to objects, refs and the index (docs/spec/SPEC-wuji-questions.md section 12),
//! declared with `Vcs`'s own signatures and a blanket impl over every `Vcs`, each method calling `Vcs`'s.
//! Every method defaults to Unavailable, so a type implementing `VcsWrites` directly writes only the methods it
//! answers; each doc is `Vcs`'s own, and its "keeps this default, Unavailable" names this default as well as
//! `Vcs`'s. The blanket impl overrides every method with `Vcs`'s, so a `Vcs`'s answers are never bypassed.
//! The trait is one declaration of its 16 methods with their docs; the split into five traits is fixed by section 12;
//! the blanket impl is its forwarding.

use super::Vcs;
use ccvcslib_data::{Revision, RevisionEntryKind, VcsError, MoveRefsOutcome, OperationLabel, Person, RefMove};
use ccvcslib_data::{IndexTreeOutcome, MergeOutcome, ReplayOutcome, TreeWithPathsOutcome, Exclude, TreeEntryAt};
use ccvcslib_data::SignedCommitOutcome;
use std::path::Path;

// Each method's doc opens with its question's number ("6. ..."), which markdown reads as a list item and the lint
// then wants the doc's later lines indented under it; the number is the method's question, not a list.
#[allow(clippy::doc_lazy_continuation)]
pub trait VcsWrites {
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

    /// 70. Packs the stored objects of `dir`'s repository with the system's own garbage-collecting maintenance; Ok
    /// also when another maintenance run holds its lock, which the system skips quietly. Runs with no time limit. A
    /// system that cannot answer keeps this default, Unavailable.
    fn pack_store(&self, _dir: &Path) -> Result<(), VcsError> {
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
}

impl<T: Vcs + ?Sized> VcsWrites for T {
    fn record_nested_repository(&self, dir: &Path, path: &str, revision: &Revision) -> Result<(), VcsError> {
        Vcs::record_nested_repository(self, dir, path, revision)
    }
    fn track_paths_with_kinds(&self, dir: &Path, paths: &[(String, RevisionEntryKind)]) -> Result<(), VcsError> {
        Vcs::track_paths_with_kinds(self, dir, paths)
    }
    fn stage_all(&self, dir: &Path) -> Result<(), VcsError> {
        Vcs::stage_all(self, dir)
    }
    fn commit_index(&self, dir: &Path, name: &str, email: &str, message: &str) -> Result<Revision, VcsError> {
        Vcs::commit_index(self, dir, name, email, message)
    }
    fn move_refs(
        &self,
        dir: &Path,
        moves: &[RefMove],
        label: Option<&OperationLabel>,
    ) -> Result<MoveRefsOutcome, VcsError> {
        Vcs::move_refs(self, dir, moves, label)
    }
    fn put_on_branch(&self, dir: &Path, branch: &str, label: Option<&OperationLabel>) -> Result<(), VcsError> {
        Vcs::put_on_branch(self, dir, branch, label)
    }
    fn commit_tree(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<Revision, VcsError> {
        Vcs::commit_tree(self, dir, tree, parents, message, author, committer)
    }
    fn commit_tree_signed_if_configured(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<SignedCommitOutcome, VcsError> {
        Vcs::commit_tree_signed_if_configured(self, dir, tree, parents, message, author, committer)
    }
    fn merge_trees(
        &self,
        dir: &Path,
        ours: &Revision,
        theirs: &Revision,
        base: Option<Revision>,
        attributes_from: &Revision,
    ) -> Result<MergeOutcome, VcsError> {
        Vcs::merge_trees(self, dir, ours, theirs, base, attributes_from)
    }
    fn replay_onto(
        &self,
        dir: &Path,
        base: &Revision,
        tip_ref: &str,
        onto: &Revision,
        attributes_from: &Revision,
    ) -> Result<ReplayOutcome, VcsError> {
        Vcs::replay_onto(self, dir, base, tip_ref, onto, attributes_from)
    }
    fn files_as_tree(&self, dir: &Path, base: &Revision, excludes: &[Exclude]) -> Result<Revision, VcsError> {
        Vcs::files_as_tree(self, dir, base, excludes)
    }
    fn index_as_tree(&self, dir: &Path) -> Result<IndexTreeOutcome, VcsError> {
        Vcs::index_as_tree(self, dir)
    }
    fn tree_with_paths(
        &self,
        dir: &Path,
        base: &Revision,
        from: &Revision,
        paths: &[String],
    ) -> Result<TreeWithPathsOutcome, VcsError> {
        Vcs::tree_with_paths(self, dir, base, from, paths)
    }
    fn pack_store(&self, dir: &Path) -> Result<(), VcsError> {
        Vcs::pack_store(self, dir)
    }
    fn write_blob(&self, dir: &Path, bytes: &[u8]) -> Result<Revision, VcsError> {
        Vcs::write_blob(self, dir, bytes)
    }
    fn tree_of_entries(&self, dir: &Path, entries: &[TreeEntryAt]) -> Result<Revision, VcsError> {
        Vcs::tree_of_entries(self, dir, entries)
    }
}
