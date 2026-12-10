//! `git_run_with_input`: `git_run_output`, a crate run over `git_spawn`, read as a `GitReply`, with per-run variables,
//! input and limit given.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are `git_run`'s in `src/git_run_tests.rs`
//! and the readers' over it in `tests/vcs/`.

use super::exit_signal::exit_signal;
use super::git_limit::GitLimit;
use super::git_reply::GitReply;
use super::git_run_output::git_run_output;
use super::masked_args::masked_args;
use super::{GitEnvPolicy, VcsError};
use std::ffi::OsStr;
use std::path::Path;

/// `git_run_output` read as a `GitReply`: its stdout on exit 0; on any other exit its exit code, stderr (as lossy
/// UTF-8), `args` (`masked_args`) and the signal that ended it (`exit_signal`), dropping stdout; Failed with
/// `git_run_output`'s failure (which names the args, `git_wait`) when git's wait failed (git was stopped and its exit
/// is unknown), NotAWorkingCopy when `cwd` does not exist or is not a folder, and Unavailable for any other error.
/// The environment, input and wait are `git_run_output`'s.
pub(crate) fn git_run_with_input<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    input: Option<&[u8]>,
    limit: GitLimit,
) -> GitReply {
    let output = match git_run_output(cwd, args, policy, env, input, limit) {
        Ok(output) => output,
        Err(VcsError::Unavailable) => return GitReply::Unavailable,
        Err(VcsError::Failed(failure)) => return GitReply::Failed(failure),
        Err(VcsError::NotAWorkingCopy) => return GitReply::NotAWorkingCopy,
        // `git_run_output` never answers Stopped: a stop reaches it as Unavailable, and `GitVcsUnder::run` answers
        // Stopped from the call scope.
        Err(VcsError::Stopped { .. }) => return GitReply::Unavailable,
    };
    if output.status.success() {
        return GitReply::Ok(output.stdout);
    }
    GitReply::Exit {
        status: output.status.code(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        args: masked_args(args),
        signal: exit_signal(&output.status),
    }
}
