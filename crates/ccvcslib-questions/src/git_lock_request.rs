use ccvcslib_data::GitEnvPolicy;
use ccvcslib_run_api::GitLockPathsRequest;
use std::path::Path;

pub(crate) fn git_lock_request(
    policy: GitEnvPolicy,
    dir: &Path,
    index: bool,
    refs: &[String],
    shallow: bool,
    config: bool,
    config_worktree: bool,
) -> GitLockPathsRequest {
    GitLockPathsRequest {
        policy,
        dir: dir.to_path_buf(),
        index,
        refs: refs.to_vec(),
        shallow,
        config,
        config_worktree,
        control: None,
    }
}
