//! `git_commit_gpgsign`: whether git's configuration in a folder says commits are signed (section 27, question 90
//! step 2).
//!
//! No sibling unit tests: it runs git, which a unit test may not; its parser (`read_gpgsign`) has its own; it is
//! proved by tests/vcs/git_vcs_signed_commits.rs.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::read_gpgsign::read_gpgsign;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git config -z --type=bool --get commit.gpgsign` in `dir`, read by `read_gpgsign`, run as question 87's read is
/// (section 20) so it reads what the `commit-tree` that follows reads. Exit 1 (not set) is false; any other reply as
/// `reply_error` reads it, so a value git cannot read as a boolean (exit 128) is Failed with git's words. Bounded,
/// with `GIT_READ_CONFIG` before the subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub(crate) fn git_commit_gpgsign(policy: GitEnvPolicy, dir: &Path) -> Result<bool, VcsError> {
    let command = ["config", "-z", "--type=bool", "--get", "commit.gpgsign"];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    match git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded) {
        GitReply::Ok(out) => read_gpgsign(&out),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        other => Err(reply_error(other)),
    }
}
