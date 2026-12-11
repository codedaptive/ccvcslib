//! `git_run_child`: a spawned git run to its end, both pipes drained, stdin fed or closed, its exit and both outputs
//! answered, for a run whose slot the caller took (`git_run_output`, `git_hook_run`, `git_run_signing`).
//!
//! No sibling unit tests: it waits on a running git, which a unit test may not; its ZITs are the readers over
//! `git_run_output`, `git_run`'s in `src/git_run_tests.rs`, `git_run_signing_integration`'s in
//! `src/git_run_signing_tests.rs`, and the commit's in `tests/vcs/git_vcs_commit_writes.rs`.

use super::git_abandon::git_abandon;
use super::git_joined_read::git_joined_read;
use super::git_limit::GitLimit;
use super::git_limit_bounds::git_limit_bounds;
use super::git_run_joined::git_run_joined;
use super::git_slot::GitSlot;
use super::git_wait::git_wait;
use super::join_before::join_before;
use super::join_given_up::join_given_up;
use super::VcsError;
use std::ffi::OsStr;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ExitStatus, Output};
use std::thread::JoinHandle;
use std::time::Instant;

/// Runs `child`, the `git <args>` started in `cwd`, to its end, holding `slot` while git runs. When `input` is Some it
/// is written to git's stdin on a thread of its own and the pipe closed after it, a write error ignored (git's exit
/// decides the answer). Stdout and stderr are each read on a thread, so a chatty git cannot fill either pipe and stall
/// while this thread waits for its exit. `limit` sets `git_wait`'s wait. After git exits, the feeder and readers are
/// joined under `git_run_joined`, which says how long `slot` is held (an unarmed run, the signing run included, frees
/// it when git is waited for, section 6 item 1) and stops the git's group when an armed call is stopped, or the
/// signing run (`GitGroup::session`), which keeps its group, reaches its limit, before they end (the threads are then
/// left to end on their own). The signing run joins the feeder and both readers with `join_before` by `limit`'s cap
/// counted from when git's wait started, since a signer still holding stdin, stdout or stderr after git exits is
/// bounded by the same total limit (section 27, step 6); every other run joins them with `join_unless_stopped`. Git's
/// exit status, stdout and stderr whatever the exit; `git_wait`'s error when it answers one (Failed when the wait
/// failed and git was stopped; Unavailable when the call was stopped or a bounded wait gave up: the answer then comes
/// at once, the feeder and readers left unjoined); Failed when a pipe cannot be read or a reader fails or panics
/// (`git_read_failure`: the read error's words, no OS error), or when the pipes were not made (`git_abandon` then
/// stops git, waits for it and gives back its slot); Unavailable when the call is stopped, or the signing run's limit
/// comes, while they are joined.
pub(crate) fn git_run_child<S: AsRef<OsStr>>(
    mut child: Child,
    slot: GitSlot,
    cwd: &Path,
    args: &[S],
    input: Option<&[u8]>,
    limit: GitLimit,
) -> Result<Output, VcsError> {
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(git_abandon(child, slot, args));
    };
    let feeder = child.stdin.take().zip(input).map(|(stdin, bytes)| feed(stdin, bytes.to_vec()));
    let (stdout, stderr) = (drain(stdout), drain(stderr));
    // The signing run's cap counts from here, as `git_wait`'s bounds do (section 27, step 6).
    let until = git_limit_bounds(limit).filter(|_| slot.group.session).map(|(_, cap)| Instant::now() + cap);
    // Taken before any join: a stopped or given-up run leaves its threads to end on their own.
    let status = git_wait(&mut child, &slot, cwd, args, limit)?;
    let (stdout, stderr) = git_run_joined(&mut child, slot, || joined(feeder, stdout, stderr, &status, args, until))?;
    Ok(Output { status, stdout, stderr })
}

/// Writes `bytes` to `stdin` on a thread of its own, then drops it, which closes the pipe and ends git's input.
fn feed(mut stdin: ChildStdin, bytes: Vec<u8>) -> JoinHandle<std::io::Result<()>> {
    std::thread::spawn(move || stdin.write_all(&bytes))
}

/// Reads `pipe` to its end on a thread of its own.
fn drain(mut pipe: impl Read + Send + 'static) -> JoinHandle<std::io::Result<Vec<u8>>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        pipe.read_to_end(&mut bytes).map(|_| bytes)
    })
}

/// Joins `feeder`, when there is one, then the `drain` threads by `git_joined_read`, all of them with `join_before` by
/// `until` (Some for the signing run: section 27, step 6): the bytes each reader read; Unavailable when the call is
/// stopped or `until` comes before they end (`join_given_up`); else `git_joined_read`'s Failed for the git run with
/// `args` that ended with `status`.
fn joined<S: AsRef<OsStr>>(
    feeder: Option<JoinHandle<std::io::Result<()>>>,
    stdout: JoinHandle<std::io::Result<Vec<u8>>>,
    stderr: JoinHandle<std::io::Result<Vec<u8>>>,
    status: &ExitStatus,
    args: &[S],
    until: Option<Instant>,
) -> Result<(Vec<u8>, Vec<u8>), VcsError> {
    // Its write result is not read: a git that stopped reading has an exit that says why.
    if feeder.is_some_and(|feeder| join_before(feeder, until).is_none()) && join_given_up(until) {
        return Err(VcsError::Unavailable);
    }
    Ok((
        git_joined_read(stdout, "stdout", status, args, until)?,
        git_joined_read(stderr, "stderr", status, args, until)?,
    ))
}
