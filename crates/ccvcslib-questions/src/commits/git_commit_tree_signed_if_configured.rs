use ccvcslib_data::{GitEnvPolicy, Person, Revision, SignedCommitOutcome, VcsError};
use ccvcslib_run_api::GitRun;
use ccvcslib_text::commit_tree_refusals;
use crate::{commit_tree_as_configured, git_commit_gpgsign};
use std::path::Path;

#[expect(clippy::too_many_arguments, reason = "question 54 plus the runner and policy")]
pub fn git_commit_tree_signed_if_configured(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<SignedCommitOutcome, VcsError> {
    commit_tree_refusals(tree, parents, message, author, committer)?;
    let sign = git_commit_gpgsign(run, policy, dir)?;
    commit_tree_as_configured(run, policy, dir, tree, parents, message, author, committer, sign)
}
