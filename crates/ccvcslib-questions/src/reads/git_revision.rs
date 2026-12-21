use crate::git_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_run_api::reply_line;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git rev-parse HEAD` in `dir`, `GIT_READ_CONFIG` before it, trimmed; an empty answer is Failed. Bounded, with
/// `GIT_ENV_STORED` then `env` as the run's own variables: question `revision` (a read) passes `GIT_READ_ENV`;
/// `git_commit_index` (a write, reading back its commit) passes none.
pub fn git_revision(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    env: &[(&str, Option<&str>)],
) -> Result<Revision, VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "HEAD"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), env].concat();
    reply_line(run.reply(&git_request(dir, &args, policy, &env, None, GitLimit::Bounded))?).map(Revision)
}
