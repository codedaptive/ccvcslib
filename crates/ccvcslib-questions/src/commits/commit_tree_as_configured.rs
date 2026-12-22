use ccvcslib_data::{GitEnvPolicy, Person, Revision, SignedCommitOutcome, VcsError};
use ccvcslib_run_api::{GitLimit, GitReply, GitRequest, GitRun, reply_error};
use ccvcslib_text::commit_tree_command;
use crate::{commit_tree_id, git_commit_tree};
use std::path::Path;

#[expect(
    clippy::too_many_arguments,
    reason = "question 54's six arguments (the folder included), the policy and the sign flag"
)]
pub(crate) fn commit_tree_as_configured(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
    sign: bool,
) -> Result<SignedCommitOutcome, VcsError> {
    let unsigned = git_commit_tree(run, policy, dir, tree, parents, message, author, committer)?;
    if !sign {
        return Ok(SignedCommitOutcome::Committed { commit: unsigned, signed: false });
    }
    let (args, env) = commit_tree_command(tree, parents, author, committer, true)?;
    let request = GitRequest::new(dir, &args, policy, &env, Some(message.as_bytes()), GitLimit::BoundedWrite);
    match run.signing(&request)? {
        reply @ GitReply::Ok(_) => Ok(SignedCommitOutcome::Committed { commit: commit_tree_id(reply)?, signed: true }),
        GitReply::Exit { signal: None, stderr, .. } => Ok(SignedCommitOutcome::SigningFailed { output: stderr }),
        other => Err(reply_error(other)),
    }
}
