//! `git_commit_with_hooks`: a commit of a tree, made once the repository's pre-commit and commit-msg hooks have run on
//! it against a private index and neither refused.
//! Its refusals before any run are covered by commit_tree_refusals_tests.rs and git_commit_with_hooks_tests.rs; what
//! git and the hooks do by the `commit_with_hooks_*` tests in tests/vcs/git_vcs_commit_writes.rs.

use super::commit_tree_refusals::commit_tree_refusals;
use super::commit_with_hooks_run::commit_with_hooks_run;
use super::git_commit_tree::git_commit_tree;
use super::hooks_run::HooksRun;
use super::{GitEnvPolicy, HookedCommit, Person, Revision, VcsError};
use std::path::Path;

/// The commit `git_commit_tree` makes of `parents`, `message`, `author`, `committer` and the private index's tree as
/// the hooks left it (`tree` when no hook stages anything), made only once the repository's pre-commit and commit-msg
/// hooks have run on `tree` and neither refused, with the message as commit-msg left it. Before any run,
/// `commit_tree_refusals` (Failed, no exit status). Then `commit_with_hooks_run` sets a private index to `tree` and
/// runs the hooks (its doc lists the steps): a hook's refusal is answered as `Refused` with nothing committed; else
/// `git_commit_tree` (bounded) of the hooked tree with the hooked message is answered as `Committed`. It moves no ref
/// and writes no index or file of `dir`'s; the index folder and the message folder are removed on every return.
pub(crate) fn git_commit_with_hooks(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<HookedCommit, VcsError> {
    commit_tree_refusals(tree, parents, message, author, committer)?;
    match commit_with_hooks_run(policy, dir, tree, message)? {
        HooksRun::Hooked { tree, message } => {
            let commit = git_commit_tree(policy, dir, &tree, parents, &message, author, committer)?;
            Ok(HookedCommit::Committed { commit, message })
        }
        HooksRun::Refused { hook, exit, output } => Ok(HookedCommit::Refused { hook, exit, output }),
    }
}
