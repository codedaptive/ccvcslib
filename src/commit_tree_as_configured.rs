//! `commit_tree_as_configured`: question 54's commit, then, when signing, the same commit signed (section 27,
//! question 90 steps 3 and 4).
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are in
//! `tests/vcs/git_vcs_signed_commits.rs`.

use super::commit_tree_command::commit_tree_command;
use super::commit_tree_id::commit_tree_id;
use super::git_commit_tree::git_commit_tree;
use super::git_reply::GitReply;
use super::git_run_signing::git_run_signing;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, Person, Revision, SignedCommitOutcome, VcsError};
use std::path::Path;

/// Not `sign`: `git_commit_tree` as it is, answered `Committed { signed: false }`. `sign`: `git_commit_tree` first,
/// so every refusal and failure of git's own checks answers as question 54's does (that commit is left
/// unreferenced), then `commit_tree_command` with `-S` in place of `--no-gpg-sign`, the same persons and env, run by
/// `git_run_signing` with `message` as stdin. Its answer must be one full id (`commit_tree_id`), answered
/// `Committed { signed: true }`; an exit with no signal is `SigningFailed` with git's stderr; a signal's exit is
/// `reply_error`'s Failed carrying it (section 25), and the stop at the limit is Unavailable.
#[expect(
    clippy::too_many_arguments,
    reason = "question 54's six arguments (the folder included), the policy and the sign flag"
)]
pub(crate) fn commit_tree_as_configured(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
    sign: bool,
) -> Result<SignedCommitOutcome, VcsError> {
    let unsigned = git_commit_tree(policy, dir, tree, parents, message, author, committer)?;
    if !sign {
        return Ok(SignedCommitOutcome::Committed { commit: unsigned, signed: false });
    }
    let (args, env) = commit_tree_command(tree, parents, author, committer, true)?;
    match git_run_signing(dir, &args, policy, &env, message.as_bytes()) {
        reply @ GitReply::Ok(_) => Ok(SignedCommitOutcome::Committed { commit: commit_tree_id(reply)?, signed: true }),
        GitReply::Exit { signal: None, stderr, .. } => Ok(SignedCommitOutcome::SigningFailed { output: stderr }),
        other => Err(reply_error(other)),
    }
}
