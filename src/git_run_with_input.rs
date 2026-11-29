//! `git_run_with_input`: `git_run_output`, a crate run over `git_spawn`, read as a `GitReply`, with per-run variables, input
//! and limit given.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are `git_run`'s in `src/git_run_tests.rs`
//! and the readers' over it in `tests/vcs/`.

use super::git_limit::GitLimit;
use super::git_reply::GitReply;
use super::git_run_output::git_run_output;
use super::GitEnvPolicy;
use std::ffi::OsStr;
use std::path::Path;

/// `git_run_output` read as a `GitReply`: its stdout on exit 0, its exit code and stderr (as lossy UTF-8) on any
/// other exit, dropping stdout, and Unavailable where `git_run_output` answers None. The environment, input and wait
/// are `git_run_output`'s.
pub(crate) fn git_run_with_input<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    input: Option<&[u8]>,
    limit: GitLimit,
) -> GitReply {
    let Some(output) = git_run_output(cwd, args, policy, env, input, limit) else {
        return GitReply::Unavailable;
    };
    if output.status.success() {
        return GitReply::Ok(output.stdout);
    }
    GitReply::Exit { status: output.status.code(), stderr: String::from_utf8_lossy(&output.stderr).into_owned() }
}
