//! `VcsHooks`: the questions of `Vcs` about the repository's hooks (docs/spec/SPEC-wuji-questions.md section 12),
//! declared with `Vcs`'s own signatures and a blanket impl over every `Vcs`, each method calling `Vcs`'s.
//! Every method defaults to Unavailable, so a type implementing `VcsHooks` directly writes only the methods it
//! answers; each doc is `Vcs`'s own, and its "keeps this default, Unavailable" names this default as well as
//! `Vcs`'s. The blanket impl overrides every method with `Vcs`'s, so a `Vcs`'s answers are never bypassed.

use super::Vcs;
use ccvcslib_data::{Revision, HookedCommit, HooksFolder, SignedHookedCommit, VcsError, Person};
use std::path::Path;

// Each method's doc opens with its question's number ("6. ..."), which markdown reads as a list item and the lint
// then wants the doc's later lines indented under it; the number is the method's question, not a list.
#[allow(clippy::doc_lazy_continuation)]
pub trait VcsHooks {
    /// 47. The absolute folder the system runs `dir`'s repository's hooks from (the shared store's `hooks` unless
    /// `core.hooksPath` sets one; a relative value resolved against the working copy's top, in a bare repository
    /// against its store), and the `core.hooksPath` value as written (None when unset), for a caller that refuses a
    /// relative one; the refusal stays the caller's. A system that cannot answer keeps this default, Unavailable.
    fn hooks_folder(&self, _dir: &Path) -> Result<HooksFolder, VcsError> {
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
}

impl<T: Vcs + ?Sized> VcsHooks for T {
    fn hooks_folder(&self, dir: &Path) -> Result<HooksFolder, VcsError> {
        Vcs::hooks_folder(self, dir)
    }
    fn commit_with_hooks(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<HookedCommit, VcsError> {
        Vcs::commit_with_hooks(self, dir, tree, parents, message, author, committer)
    }
    fn commit_with_hooks_signed_if_configured(
        &self,
        dir: &Path,
        tree: &Revision,
        parents: &[Revision],
        message: &str,
        author: Option<Person>,
        committer: Option<Person>,
    ) -> Result<SignedHookedCommit, VcsError> {
        Vcs::commit_with_hooks_signed_if_configured(self, dir, tree, parents, message, author, committer)
    }
}
