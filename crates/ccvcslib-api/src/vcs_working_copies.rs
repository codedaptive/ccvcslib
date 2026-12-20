//! `VcsWorkingCopies`: the questions of `Vcs` that make and change working copies (docs/spec/SPEC-wuji-questions.md
//! section 12), declared with `Vcs`'s own signatures and a blanket impl over every `Vcs`, each method calling `Vcs`'s.
//! Every method defaults to Unavailable, so a type implementing `VcsWorkingCopies` directly writes only the methods it
//! answers; each doc is `Vcs`'s own, and its "keeps this default, Unavailable" names this default as well as
//! `Vcs`'s. The blanket impl overrides every method with `Vcs`'s, so a `Vcs`'s answers are never bypassed.
//! The trait is one declaration of its 12 methods with their docs; the split into five traits is fixed by section 12;
//! the blanket impl is its forwarding.

use super::Vcs;
use ccvcslib_data::{Revision, VcsError, MoveOutcome};
use std::path::Path;

// Each method's doc opens with its question's number ("6. ..."), which markdown reads as a list item and the lint
// then wants the doc's later lines indented under it; the number is the method's question, not a list.
#[allow(clippy::doc_lazy_continuation)]
pub trait VcsWorkingCopies {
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

    /// 22. Makes an empty repository in the existing folder `dir`. Runs with no time limit: a write of a working copy
    /// takes as long as the repository needs. A system that cannot answer keeps this default, Unavailable. Answers
    /// what Tensile's runners ask git when they make a sealed copy and each of its submodules.
    fn make_repository(&self, _dir: &Path) -> Result<(), VcsError> {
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

    /// 85. Makes `dir`'s working copy whole and turns its partial checkout off: every file the partial patterns left
    /// out is written, no path stays left out, and a local edit, a deleted file and an untracked file are kept. A copy
    /// already whole is left as it is; one with no index file yet, as question 64 leaves one, is filled whole (as
    /// question 65 does) and then turned off; a repeat after a stopped call finishes the work. Nothing is refused
    /// before it runs. A system that cannot answer keeps this default, Unavailable.
    fn sparse_off(&self, _dir: &Path) -> Result<(), VcsError> {
        Err(VcsError::Unavailable)
    }
}

impl<T: Vcs + ?Sized> VcsWorkingCopies for T {
    fn make_working_copy_at(&self, dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError> {
        Vcs::make_working_copy_at(self, dir, revision, into)
    }
    fn make_repository(&self, dir: &Path) -> Result<(), VcsError> {
        Vcs::make_repository(self, dir)
    }
    fn copy_repository_at(&self, dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError> {
        Vcs::copy_repository_at(self, dir, revision, into)
    }
    fn set_index(&self, dir: &Path, tree: &Revision) -> Result<(), VcsError> {
        Vcs::set_index(self, dir, tree)
    }
    fn move_working_copy(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<MoveOutcome, VcsError> {
        Vcs::move_working_copy(self, dir, from, to)
    }
    fn write_paths_from(&self, dir: &Path, tree: &Revision, paths: &[String]) -> Result<(), VcsError> {
        Vcs::write_paths_from(self, dir, tree, paths)
    }
    fn make_empty_working_copy(
        &self,
        dir: &Path,
        into: &Path,
        revision: &Revision,
        branch: Option<&str>,
    ) -> Result<(), VcsError> {
        Vcs::make_empty_working_copy(self, dir, into, revision, branch)
    }
    fn fill_working_copy(&self, dir: &Path) -> Result<(), VcsError> {
        Vcs::fill_working_copy(self, dir)
    }
    fn choose_paths(&self, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
        Vcs::choose_paths(self, dir, paths)
    }
    fn add_paths(&self, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
        Vcs::add_paths(self, dir, paths)
    }
    fn remove_working_copy(&self, dir: &Path, copy: &Path, even_with_changes: bool) -> Result<(), VcsError> {
        Vcs::remove_working_copy(self, dir, copy, even_with_changes)
    }
    fn sparse_off(&self, dir: &Path) -> Result<(), VcsError> {
        Vcs::sparse_off(self, dir)
    }
}
