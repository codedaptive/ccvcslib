//! `git_commit_with_hooks_signed_if_configured`: question 91, question 74's commit signed when git's configuration
//! says commits are signed (section 27).
//!
//! Its refusal before any run is covered by git_commit_with_hooks_signed_if_configured_tests.rs; what git and the
//! hooks do by tests/vcs/git_vcs_signed_commits.rs.

use super::commit_tree_as_configured::commit_tree_as_configured;
use super::commit_tree_refusals::commit_tree_refusals;
use super::commit_with_hooks_run::commit_with_hooks_run;
use super::git_commit_gpgsign::git_commit_gpgsign;
use super::hooks_run::HooksRun;
use super::{GitEnvPolicy, Person, Revision, SignedCommitOutcome, SignedHookedCommit, VcsError};
use std::path::Path;

/// Question 74 (`git_commit_with_hooks`) in every step but two. `commit_tree_refusals` before anything runs (Failed,
/// no exit status); then `git_commit_gpgsign`'s bounded read of `commit.gpgsign` in `dir`, before the private index is
/// set, so a value git cannot read as a boolean is Failed before any hook runs; then `commit_with_hooks_run` (its doc
/// lists the steps): a hook's refusal is `Refused` and no signing run starts; else `commit_tree_as_configured` of the
/// hooked tree with the hooked message, signing exactly when that read says true, in place of question 74's
/// `git_commit_tree`: its `Committed` is answered `Committed` with the hooked message, its `SigningFailed` as
/// `SigningFailed` (the unsigned commit is left unreferenced, and the hooks have run).
pub(crate) fn git_commit_with_hooks_signed_if_configured(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<SignedHookedCommit, VcsError> {
    commit_tree_refusals(tree, parents, message, author, committer)?;
    let sign = git_commit_gpgsign(policy, dir)?;
    match commit_with_hooks_run(policy, dir, tree, message)? {
        HooksRun::Refused { hook, exit, output } => Ok(SignedHookedCommit::Refused { hook, exit, output }),
        HooksRun::Hooked { tree, message } => {
            match commit_tree_as_configured(policy, dir, &tree, parents, &message, author, committer, sign)? {
                SignedCommitOutcome::Committed { commit, signed } => {
                    Ok(SignedHookedCommit::Committed { commit, message, signed })
                }
                SignedCommitOutcome::SigningFailed { output } => Ok(SignedHookedCommit::SigningFailed { output }),
            }
        }
    }
}
