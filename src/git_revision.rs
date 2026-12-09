//! `git_revision`: the commit checked out in a working copy.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_with_input::git_run_with_input;
use super::reply_line::reply_line;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git rev-parse HEAD` in `dir`, `GIT_READ_CONFIG` before it, trimmed; an empty answer is Failed. Bounded, with
/// `GIT_ENV_STORED` then `env` as the run's own variables: question `revision` (a read) passes `GIT_READ_ENV`;
/// `git_commit_index` (a write, reading back its commit) passes none.
pub(crate) fn git_revision(
    policy: GitEnvPolicy,
    dir: &Path,
    env: &[(&str, Option<&str>)],
) -> Result<Revision, VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "HEAD"]].concat();
    let env = [GIT_ENV_STORED.as_slice(), env].concat();
    reply_line(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded)).map(Revision)
}
