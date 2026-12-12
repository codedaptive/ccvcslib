//! `git_run_child`: a spawned git run to its end, both pipes drained, stdin fed or closed, its exit and both outputs
//! answered, for a run whose slot the caller took (`git_run_output`, `git_hook_run`, `git_run_signing`).
//!
//! No sibling unit tests: it waits on a running git, which a unit test may not; its ZITs are the readers over
//! `git_run_output`, `git_run`'s in `src/git_run_tests.rs`, `git_run_signing_integration`'s in
//! `src/git_run_signing_tests.rs`, and the commit's in `tests/vcs/git_vcs_commit_writes.rs`.

use super::counted_read::CountedRead;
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
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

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
    let seen = Arc::new(AtomicU64::new(0));
    let stdout = drain(CountedRead { inner: stdout, seen: Arc::clone(&seen) });
    let stderr = drain(CountedRead { inner: stderr, seen: Arc::clone(&seen) });
    let until = git_limit_bounds(limit).filter(|_| slot.group.session).map(|(_, cap)| Instant::now() + cap);
    let status = git_wait(&mut child, &slot, cwd, args, limit, &seen)?;
    let (stdout, stderr) = git_run_joined(&mut child, slot, || joined(feeder, stdout, stderr, &status, args, until))?;
    Ok(Output { status, stdout, stderr })
}

/// Writes `bytes` to `stdin` on a thread of its own, then drops it, which closes the pipe and ends git's input.
fn feed(mut stdin: ChildStdin, bytes: Vec<u8>) -> JoinHandle<std::io::Result<()>> {
    std::thread::spawn(move || stdin.write_all(&bytes))
}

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
