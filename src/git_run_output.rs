//! `git_run_output`, one of the crate's two runs over `git_spawn` (the other is `git_run_counted`): `git <args>` in a
//! directory, bounded or not, both pipes drained, stdin given or closed, its exit and both outputs answered.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are the readers over it, `git_run`'s in
//! `src/git_run_tests.rs`, and the commit's in `tests/vcs/git_vcs_commit_writes.rs`.

use super::git_limit::GitLimit;
use super::git_run_child::git_run_child;
use super::git_spawn::git_spawn;
use super::{GitEnvPolicy, VcsError};
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Output, Stdio};

/// Runs `git_spawn`'s `git <args>` in `cwd` under `policy` with this run's `env`, its slot taken before the spawn, then
/// `git_run_child` runs it to its end and gives the slot back (once git exits when the call is unarmed, else once the
/// readers end or its stop finishes: `git_run_joined`). Stdin is closed when `input` is
/// None; otherwise `input` is written to it on a thread of its own and the pipe closed after it, a write error ignored
/// (git's exit decides the answer). Stdout and stderr are each read on a thread, so a chatty git cannot fill either
/// pipe and stall while this thread waits for its exit. `limit` sets `git_wait`'s wait. Git's exit status, stdout and
/// stderr whatever the exit; `git_spawn`'s error when it answers one (NotAWorkingCopy when `cwd` does not exist or is
/// not a folder; Failed when git cannot be started; Unavailable when there is no git or the call is stopped before git
/// starts; Stopped when the call stops before a try to start git (`start_retry` checks before each try));
/// otherwise `git_run_child`'s error: Failed when git's wait failed and git was stopped, or when a pipe cannot be read
/// or a reader thread fails or panics; Unavailable when the call is stopped while git runs or its readers are joined
/// (which `GitVcsUnder::run` answers as Stopped) or a bounded wait or the signing run's joins give up.
pub(crate) fn git_run_output<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    input: Option<&[u8]>,
    limit: GitLimit,
) -> Result<Output, VcsError> {
    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::null() };
    let (child, slot) = git_spawn(cwd, args, policy, env, stdin)?;
    git_run_child(child, slot, cwd, args, input, limit)
}
