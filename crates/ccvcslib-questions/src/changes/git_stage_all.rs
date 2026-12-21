use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitLimit, GitRun, reply_bytes};
use ccvcslib_text::{GIT_ENV_STORED, GIT_NO_HOOKS};
use crate::git_request;
use std::path::Path;

pub fn git_stage_all(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let locks = run.lock_paths(&crate::git_lock_request(policy, dir, true, &[], false, false, false))?;
    let args = ["-c", "core.autocrlf=false", "-c", GIT_NO_HOOKS, "add", "-A", "--", "."];
    let request = git_request(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    let (reply, _) = run.locks_left_after(&locks, || run.reply(&request));
    reply_bytes(reply?).map(drop)
}
