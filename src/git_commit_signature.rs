//! `git_commit_signature`: the verdict git gives a commit's signature, with its signer and key.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its reads (`parse_commit_signature`,
//! `has_signature_header`) have their own; it is proved by tests/vcs/git_vcs_commit_signature.rs.

use super::check_full_revision_id::check_full_revision_id;
use super::commit_object::commit_object;
use super::exit_signal::exit_signal;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_reply::GitReply;
use super::git_run_output::git_run_output;
use super::git_run_with_input::git_run_with_input;
use super::has_signature_header::has_signature_header;
use super::masked_args::masked_args;
use super::parse_commit_signature::parse_commit_signature;
use super::reply_bytes::reply_bytes;
use super::reply_error::reply_error;
use super::{CommitSignature, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

pub(crate) fn git_commit_signature(
    policy: GitEnvPolicy,
    dir: &Path,
    commit: &Revision,
) -> Result<CommitSignature, VcsError> {
    check_full_revision_id(commit)?;
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    let input = format!("{}\n", commit.0);
    let batch_args = [GIT_READ_CONFIG.as_slice(), &["cat-file", "--batch"]].concat();
    let reply = git_run_with_input(dir, &batch_args, policy, &env, Some(input.as_bytes()), GitLimit::Bounded);
    let batch = reply_bytes(reply)?;
    let object = commit_object(&batch, commit)?;
    let log = [
        "log",
        "-1",
        "--no-walk",
        "--no-show-signature",
        "--format=%G?%x00%GS%x00%GK",
        "--end-of-options",
        &commit.0,
        "--",
    ];
    let args = [GIT_READ_CONFIG.as_slice(), &log].concat();
    let output = git_run_output(dir, &args, policy, &env, None, GitLimit::Bounded)?;
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    if !output.status.success() {
        let (status, signal) = (output.status.code(), exit_signal(&output.status));
        return Err(reply_error(GitReply::Exit { status, stderr, args: masked_args(&args), signal }));
    }
    parse_commit_signature(&output.stdout, &stderr, || has_signature_header(object))
}
