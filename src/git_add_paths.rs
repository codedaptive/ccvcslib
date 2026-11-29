//! `git_add_paths`: question 66, adding folders to those a partial working copy holds and writing them.
//! Its answers before git runs are covered by git_add_paths_tests.rs; what git writes by
//! tests/vcs/git_vcs_working_copy_writes.rs.

use super::check_cone_paths::check_cone_paths;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_run_with_input::git_run_with_input;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// Adds `paths` to the folders `dir`'s partial working copy holds and writes them. Before anything runs:
/// `check_cone_paths`' refusal. Then one run in `dir` with no time limit, `GIT_ENV_STORED` and
/// `GIT_LITERAL_PATHSPECS=1`: `sparse-checkout add -- <paths...>`; no paths adds nothing. On a copy that is not
/// partial git refuses (exit 128), Failed with its exit code and words; Unavailable when git cannot run.
pub(crate) fn git_add_paths(policy: GitEnvPolicy, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
    check_cone_paths(paths)?;
    let env: Vec<_> = std::iter::once(("GIT_LITERAL_PATHSPECS", Some("1"))).chain(GIT_ENV_STORED).collect();
    let args = ["sparse-checkout", "add", "--"].into_iter().chain(paths.iter().map(String::as_str)).collect::<Vec<_>>();
    reply_bytes(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Unlimited)).map(drop)
}
