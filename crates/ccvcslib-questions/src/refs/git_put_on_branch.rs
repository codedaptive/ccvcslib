//! `git_put_on_branch`: question 53, pointing a working copy's HEAD at an existing branch.

use ccvcslib_text::check_full_ref_name;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use crate::git_ref_value;
use ccvcslib_run_api::GitReply;
use ccvcslib_git_run::git_run_lock_paths;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::label_env;
use ccvcslib_git_run::locks_left_after;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{GitEnvPolicy, OperationLabel, VcsError};
use std::path::Path;

/// `git symbolic-ref --end-of-options HEAD <branch>` in `dir`, one run with no time limit (stopped only by the caller's
/// deadline or cancel handle) that points `dir`'s working copy's HEAD at `branch` and touches no file and no
/// index. Before anything runs: a refused label (`label_env`) is Failed, a `branch` not starting with `refs/` is
/// Failed("not a full ref name") and one holding a NUL or line break is Failed naming it. Then `git_ref_value` reads
/// `branch`: absent is Failed("no such ref: <branch>") with HEAD untouched. The run's env is `GIT_ENV_STORED`
/// plus the label's pair; a refusal is `reply_error`'s.
/// Lock paths: HEAD's and packed-refs' (`git_run_lock_paths`), named by `locks_left_after` for the run alone.
pub fn git_put_on_branch(
    policy: GitEnvPolicy,
    dir: &Path,
    branch: &str,
    label: Option<&OperationLabel>,
) -> Result<(), VcsError> {
    let label = label_env(label)?;
    check_full_ref_name(branch)?;
    if git_ref_value(&ccvcslib_git_run::RealGitRun, policy, dir, branch, &[])?.is_none() {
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
