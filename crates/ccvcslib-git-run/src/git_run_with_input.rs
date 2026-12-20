//! `git_run_with_input`: `git_run_output`, a crate run over `git_spawn`, read as a `GitReply`, with per-run variables,
//! input and limit given.
//!
//! and the readers' over it in `tests/vcs/`.

use ccvcslib_run_api::GitLimit;
use ccvcslib_run_api::GitReply;
use super::git_reply_from::git_reply_from;
use super::git_run_output::git_run_output;
use ccvcslib_data::GitEnvPolicy;
use std::ffi::OsStr;
use std::path::Path;

/// `git_run_output` read as a `GitReply` (`git_reply_from`): its stdout on exit 0; on any other exit its exit code,
/// stderr, args and signal; Failed when git could not be started, its wait failed or its output could not be read,
/// NotAWorkingCopy when `cwd` does not exist or is not a folder, and Unavailable for any other error. The environment,
/// input and wait are `git_run_output`'s.
pub fn git_run_with_input<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    input: Option<&[u8]>,
    limit: GitLimit,
) -> GitReply {
    git_reply_from(git_run_output(cwd, args, policy, env, input, limit), args)
}
