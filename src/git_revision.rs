//! `git_revision`: the commit checked out in a working copy.

use super::git_limit::GitLimit;
use super::git_run_with_input::git_run_with_input;
use super::reply_line::reply_line;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git rev-parse HEAD` in `dir`, trimmed; an empty answer is Failed. Bounded, with `env` as the run's own variables:
/// question `revision` (a read) passes `GIT_READ_ENV`; `git_commit_index` (a write) passes none.
pub(crate) fn git_revision(policy: GitEnvPolicy, dir: &Path, env: &[(&str, Option<&str>)]) -> Result<Revision, VcsError> {
    reply_line(git_run_with_input(dir, &["rev-parse", "HEAD"], policy, env, None, GitLimit::Bounded)).map(Revision)
}
