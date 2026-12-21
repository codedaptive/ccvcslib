use ccvcslib_run_api::GitRun;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

pub fn git_fill_working_copy(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let request = |args: &[&str]| run.reply(&GitRequest::new(dir, args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited));
    let locks = run.lock_paths(&crate::git_lock_request(policy, dir, true, &[], false, false, false))?;
    reply_bytes(run.locks_left_after(&locks, || request(&["read-tree", "--reset", "--no-sparse-checkout", "HEAD"])).0?)?;
    reply_bytes(run.locks_left_after(&locks, || request(&["checkout-index", "-a", "-f", "-u", "--ignore-skip-worktree-bits"])).0?)
        .map(|_| ())
}
