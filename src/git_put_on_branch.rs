//! `git_put_on_branch`: question 53, pointing a working copy's HEAD at an existing branch.

use super::check_full_ref_name::check_full_ref_name;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_ref_value::git_ref_value;
use super::git_reply::GitReply;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_with_input::git_run_with_input;
use super::label_env::label_env;
use super::locks_left_after::locks_left_after;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, OperationLabel, VcsError};
use std::path::Path;

/// `git symbolic-ref --end-of-options HEAD <branch>` in `dir`, one run with no time limit (stopped only by the caller's
/// deadline or cancel handle) that points `dir`'s working copy's HEAD at `branch` and touches no file and no
/// index. Before anything runs: a refused label (`label_env`) is Failed, a `branch` not starting with `refs/` is
/// Failed("not a full ref name") and one holding a NUL or line break is Failed naming it. Then `git_ref_value` reads
/// `branch`: absent is Failed("no such ref: <branch>") with HEAD untouched. The run's env is `GIT_ENV_STORED`
/// plus the label's pair; a refusal is `reply_error`'s.
/// Lock paths: HEAD's and packed-refs' (`git_run_lock_paths`), named by `locks_left_after` for the run alone.
pub(crate) fn git_put_on_branch(
    policy: GitEnvPolicy,
    dir: &Path,
    branch: &str,
    label: Option<&OperationLabel>,
) -> Result<(), VcsError> {
    let label = label_env(label)?;
    check_full_ref_name(branch)?;
    if git_ref_value(policy, dir, branch, &[])?.is_none() {
        return Err(VcsError::Failed(format!("no such ref: {branch}").into()));
    }
    let env: Vec<_> = GIT_ENV_STORED.into_iter().chain(label).collect();
    let args = ["symbolic-ref", "--end-of-options", "HEAD", branch];
    let locks = git_run_lock_paths(policy, dir, false, &["HEAD".to_string()], false, false)?;
    match locks_left_after(&locks, || git_run_with_input(dir, &args, policy, &env, None, GitLimit::Unlimited)) {
        GitReply::Ok(_) => Ok(()),
        refused => Err(reply_error(refused)),
    }
}
