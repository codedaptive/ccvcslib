use ccvcslib_run_api::GitLimit;
use crate::{git_run_child, read_all};
use crate::git_spawn;
use ccvcslib_data::{GitEnvPolicy, VcsError};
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
pub fn git_run_output<S: AsRef<OsStr>>(
    cwd: &Path,
    args: &[S],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    input: Option<&[u8]>,
    limit: GitLimit,
) -> Result<Output, VcsError> {
    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::null() };
    let (child, slot) = git_spawn(cwd, args, policy, env, stdin)?;
    let (status, stdout, stderr) = git_run_child(child, slot, cwd, args, input, limit, read_all)?;
    Ok(Output { status, stdout, stderr })
}
