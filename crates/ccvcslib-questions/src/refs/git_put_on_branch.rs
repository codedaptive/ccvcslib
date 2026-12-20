use ccvcslib_data::{GitEnvPolicy, OperationLabel, VcsError};
use ccvcslib_run_api::{GitLimit, GitLockPathsRequest, GitReply, GitRun, reply_error};
use ccvcslib_text::{GIT_ENV_STORED, check_full_ref_name, label_env};
use crate::{git_ref_value, git_request};
use std::path::Path;

pub fn git_put_on_branch(
    run: &impl GitRun,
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
    let locks = run.lock_paths(&GitLockPathsRequest {
        policy,
        dir: dir.to_path_buf(),
        index: false,
        refs: vec!["HEAD".into()],
        shallow: false,
        config: false,
        config_worktree: false,
        control: None,
    })?;
    let request = git_request(dir, &args, policy, &env, None, GitLimit::Unlimited);
    let (reply, _) = run.locks_left_after(&locks, || run.reply(&request));
    match reply? {
        GitReply::Ok(_) => Ok(()),
        refused => Err(reply_error(refused)),
    }
}
