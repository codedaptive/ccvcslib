use ccvcslib_data::{GitEnvPolicy, Person, Revision, VcsError};
use ccvcslib_run_api::{GitLimit, GitRequest, GitRun};
use ccvcslib_text::{commit_tree_command, commit_tree_refusals};
use crate::commit_tree_id;
use std::path::Path;

#[expect(clippy::too_many_arguments, reason = "question 54 plus the runner and policy")]
pub fn git_commit_tree(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<Revision, VcsError> {
    commit_tree_refusals(tree, parents, message, author, committer)?;
    let (args, env) = commit_tree_command(tree, parents, author, committer, false)?;
    commit_tree_id(run.reply(&GitRequest::new(dir, &args, policy, &env, Some(message.as_bytes()), GitLimit::Bounded))?)
}
