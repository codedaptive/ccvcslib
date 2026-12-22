use ccvcslib_run_api::{reply_bytes, GitFiles, GitLimit, GitRequest, GitRun};
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_text::GIT_NO_HOOKS;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

pub fn git_make_repository(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<(), VcsError> {
    let locks = if run.armed() && files.kind(&dir.join(".git"), false).is_ok() {
        run.lock_paths(&crate::git_lock_request(policy, dir, false, &[], false, true, false))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let args = ["-c", GIT_NO_HOOKS, "init", "-q"];
    let request = GitRequest::new(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    reply_bytes(run.locks_left_after(&locks, || run.reply(&request)).0?).map(drop)
}
