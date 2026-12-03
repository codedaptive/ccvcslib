//! `git_run`: the crate's bounded git run over `git_spawn` with stdin closed, for the read questions that pass no
//! other per-run variables; a read that passes its own calls `git_run_with_input` with them, and a write's runs,
//! the reads it makes for itself included, call `git_run_with_input`, `git_run_output` or `git_run_unlimited` without `GIT_READ_ENV`.

use super::git_limit::GitLimit;
use super::git_read_env::GIT_READ_ENV;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::GitEnvPolicy;
use std::path::Path;

/// `git_run_with_input` with `GIT_READ_ENV` (`GIT_NO_LAZY_FETCH=1`, so a read never fetches a missing object from a
/// promisor remote) as its per-run variables, no input and `GitLimit::Bounded`: `git <args>` in `cwd` with stdin
/// closed, stopped when stuck, past its cap, or when the call is stopped, its environment otherwise set by `policy` as
/// `git_run_output` says.
pub(crate) fn git_run(cwd: &Path, args: &[&str], policy: GitEnvPolicy) -> GitReply {
    git_run_with_input(cwd, args, policy, &GIT_READ_ENV, None, GitLimit::Bounded)
}
