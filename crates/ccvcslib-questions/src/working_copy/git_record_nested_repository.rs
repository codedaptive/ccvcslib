use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitLimit, GitLockPathsRequest, GitRun, reply_bytes};
use ccvcslib_text::{GIT_ENV_STORED, is_revision_id};
use crate::git_request;
use std::path::Path;

pub fn git_record_nested_repository(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    path: &str,
    revision: &Revision,
) -> Result<(), VcsError> {
    if !is_revision_id(&revision.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    if path.is_empty() {
        return Err(VcsError::Failed("empty nested repository path".into()));
    }
    let locks = run.lock_paths(&GitLockPathsRequest {
        policy,
        dir: dir.to_path_buf(),
        index: true,
        refs: vec![],
        shallow: false,
        config: false,
        config_worktree: false,
        control: None,
    })?;
    let cacheinfo = format!("160000,{},{path}", revision.0);
    let args = ["-c", "core.autocrlf=false", "update-index", "--add", "--cacheinfo", &cacheinfo];
    let request = git_request(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    let (reply, _) = run.locks_left_after(&locks, || run.reply(&request));
    reply_bytes(reply?).map(drop)
}
