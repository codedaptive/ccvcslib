use ccvcslib_run_api::GitLockPathsRequest;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitRun;
use crate::classify_fetch_ref;
use ccvcslib_text::fetch_ref_args;
use ccvcslib_run_api::GitLimit;
use ccvcslib_data::{FetchOutcome, GitEnvPolicy, VcsError};
use std::path::Path;

pub fn git_fetch_ref(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    remote: &str,
    remote_ref: &str,
    local_ref: &str,
) -> Result<FetchOutcome, VcsError> {
    let args = fetch_ref_args(remote, remote_ref, local_ref)?;
    let locks = run.lock_paths(&GitLockPathsRequest {
        policy,
        dir: dir.to_path_buf(),
        index: false,
        refs: vec![local_ref.to_owned()],
        shallow: true,
        config: false,
        config_worktree: false,
        control: None,
    })?;
    let req = crate::git_request(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    let (reply, _) = run.locks_left_after(&locks, || run.reply(&req));
    classify_fetch_ref(reply?, remote_ref)
}
