//! `git_run_child`: a spawned git run to its end, both pipes drained, stdin fed or closed, its exit and both outputs
//! answered, for a run whose slot the caller took (`git_run_output`, `git_hook_run`).
//!
//! No sibling unit tests: it waits on a running git, which a unit test may not; its ZITs are the readers over
//! `git_run_output`, `git_run`'s in `src/git_run_tests.rs`, and the commit's in `tests/vcs/git_vcs_commit_writes.rs`.

use super::call_scope::CallScope;
use super::git_abandon::git_abandon;
use super::git_limit::GitLimit;
use super::git_run_joined::git_run_joined;
use super::git_slot::GitSlot;
use super::git_wait::git_wait;
use super::join_unless_stopped::join_unless_stopped;
use super::VcsError;
use std::ffi::OsStr;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Output};
use std::thread::JoinHandle;

/// Runs `child`, the `git <args>` started in `cwd`, to its end, holding `slot` while git runs. When `input` is Some it
/// is written to git's stdin on a thread of its own and the pipe closed after it, a write error ignored (git's exit
/// decides the answer). Stdout and stderr are each read on a thread, so a chatty git cannot fill either pipe and stall
/// while this thread waits for its exit. `limit` sets `git_wait`'s wait. After git exits, the feeder and readers are
/// joined with `join_unless_stopped` under `git_run_joined`, which says how long `slot` is held and stops the git's
/// group when an armed call is stopped before they end (the threads are then left to end on their own). Git's exit
/// status, stdout and stderr whatever the exit; `git_wait`'s error when it answers one (Failed when the wait failed
/// and git was stopped; Unavailable when the call was stopped or a bounded wait gave up: the answer then comes at
/// once, the feeder and readers left unjoined); Unavailable when a pipe cannot be read (`git_abandon` then stops git,
/// waits for it and gives back its slot), the call is stopped while they are joined, or a reader thread fails.
pub(crate) fn git_run_child<S: AsRef<OsStr>>(
    mut child: Child,
    slot: GitSlot,
    cwd: &Path,
    args: &[S],
    input: Option<&[u8]>,
    limit: GitLimit,
) -> Result<Output, VcsError> {
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        git_abandon(child, slot);
        return Err(VcsError::Unavailable);
    };
    let feeder = child.stdin.take().zip(input).map(|(stdin, bytes)| feed(stdin, bytes.to_vec()));
    let (stdout, stderr) = (drain(stdout), drain(stderr));
    // Taken before any join: a stopped or given-up run leaves its threads to end on their own.
    let status = git_wait(&mut child, &slot, cwd, args, limit)?;
    let (stdout, stderr) = git_run_joined(&mut child, slot, || joined(feeder, stdout, stderr))?;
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

/// Joins `feeder`, when there is one, then the `drain` threads, each with `join_unless_stopped`: the bytes each
/// reader read, or None when the call is stopped before they end, or a reader panicked or its read failed.
fn joined(
    feeder: Option<JoinHandle<std::io::Result<()>>>,
    stdout: JoinHandle<std::io::Result<Vec<u8>>>,
    stderr: JoinHandle<std::io::Result<Vec<u8>>>,
) -> Option<(Vec<u8>, Vec<u8>)> {
    // Its write result is not read: a git that stopped reading has an exit that says why.
    if feeder.is_some_and(|feeder| join_unless_stopped(feeder).is_none()) && CallScope::check().is_some() {
        return None;
    }
    Some((join_unless_stopped(stdout)?.ok()?, join_unless_stopped(stderr)?.ok()?))
}
