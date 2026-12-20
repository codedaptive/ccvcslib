use crate::git_is_sparse;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_git_run::git_fill_through_own_index;
use ccvcslib_run_api::{reply_bytes, reply_utf8_line, GitFiles, GitLimit, GitRun};
use ccvcslib_text::{GIT_ENV_STORED, GIT_READ_CONFIG};
use std::path::Path;

pub fn git_sparse_off(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<(), VcsError> {
    let locks = run.lock_paths(&crate::git_lock_request(policy, dir, true, &[], false, true, true))?;
    let reply = |args: &[&str], limit| run.reply(&crate::git_request(dir, args, policy, &GIT_ENV_STORED, None, limit));
    let index_read = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--git-path", "index"]].concat();
    let index = dir.join(reply_utf8_line(reply(&index_read, GitLimit::Bounded)?)?);
    if !files.exists(&index) {
        git_fill_through_own_index(policy, dir, &index)?;
    } else if !crate::is_partial_copy(run, policy, dir, &GIT_ENV_STORED, &[], GitLimit::Bounded)?
        && !git_is_sparse(run, files, policy, dir)?
    {
        return Ok(());
    }
    let (disabled, _) = run.locks_left_after(&locks, || reply(&["sparse-checkout", "disable"], GitLimit::Unlimited));
    reply_bytes(disabled?).map(drop)
}
