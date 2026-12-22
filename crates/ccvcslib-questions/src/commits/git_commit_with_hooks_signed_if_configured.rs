use crate::commit_tree_as_configured;
use ccvcslib_text::commit_tree_refusals;
use super::commit_with_hooks_run;
use ccvcslib_run_api::{GitFiles, GitRun};
use crate::git_commit_gpgsign;
use ccvcslib_data::HooksRun;
use ccvcslib_data::{GitEnvPolicy, Person, Revision, SignedCommitOutcome, SignedHookedCommit, VcsError};
use std::path::Path;

#[expect(clippy::too_many_arguments, reason = "the commit question plus policy, runner and files")]
pub fn git_commit_with_hooks_signed_if_configured(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<SignedHookedCommit, VcsError> {
    commit_tree_refusals(tree, parents, message, author, committer)?;
    let sign = git_commit_gpgsign(run, policy, dir)?;
    match commit_with_hooks_run(run, files, policy, dir, tree, message)? {
        HooksRun::Refused { hook, exit, output } => Ok(SignedHookedCommit::Refused { hook, exit, output }),
        HooksRun::Hooked { tree, message } => {
            match commit_tree_as_configured(run, policy, dir, &tree, parents, &message, author, committer, sign)? {
                SignedCommitOutcome::Committed { commit, signed } => {
                    Ok(SignedHookedCommit::Committed { commit, message, signed })
                }
                SignedCommitOutcome::SigningFailed { output } => Ok(SignedHookedCommit::SigningFailed { output }),
            }
        }
    }
}
