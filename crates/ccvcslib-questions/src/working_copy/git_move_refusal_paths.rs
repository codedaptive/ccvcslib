use ccvcslib_run_api::GitRun;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::paths_in_the_way;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

pub(crate) fn git_move_refusal_paths(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    from: &Revision,
    to: &Revision,
    named: &str,
) -> Result<Vec<String>, VcsError> {
    let read = |command: &[&str]| {
        let args = [GIT_READ_CONFIG.as_slice(), command].concat();
        reply_bytes(run.reply(&GitRequest::new(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited))?)
    };
    let changed = read(&["diff", "--name-only", "-z", "--no-renames", "--end-of-options", &from.0, &to.0, "--"])?;
    let staged = read(&["diff-index", "--cached", "--name-only", "-z", "--end-of-options", &from.0, "--"])?;
    let worktree =
        read(&["ls-files", "-z", "-t", "-m", "-d", "-o", "--exclude-standard", "--full-name", "--", ":/"])?;
    Ok(paths_in_the_way(&changed, &staged, &worktree, named))
}
