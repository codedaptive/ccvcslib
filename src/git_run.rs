//! `git_run`: the crate's bounded git run over `git_spawn` with stdin closed, for the reads of questions 3 to 20 that
//! pass no other per-run variables, and for `GitVcs::release_tags`' `ls-remote`, which takes the read config and the
//! stored-object variables harmlessly. A read that passes its own variables calls `git_run_with_input` with them, and
//! a write's runs call `git_run_with_input`, `git_run_output` or `git_run_unlimited` without `GIT_READ_ENV`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::GitEnvPolicy;
use std::path::Path;

/// `git_run_with_input` of `GIT_READ_CONFIG` then `args` (so a diff against the working copy writes no refreshed
/// index), with `GIT_ENV_STORED` (the objects as stored, no advice hint) and `GIT_READ_ENV` (`GIT_NO_LAZY_FETCH=1`, so
/// a read never fetches a missing object from a promisor remote) as its per-run variables, no input and
/// `GitLimit::Bounded`: `git <args>` in `cwd` with stdin closed, stopped when stuck, past its cap, or when the call is
/// stopped, its environment otherwise set by `policy` as `git_run_output` says.
pub(crate) fn git_run(cwd: &Path, args: &[&str], policy: GitEnvPolicy) -> GitReply {
    let env = [GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat();
    git_run_with_input(cwd, &[GIT_READ_CONFIG.as_slice(), args].concat(), policy, &env, None, GitLimit::Bounded)
}
