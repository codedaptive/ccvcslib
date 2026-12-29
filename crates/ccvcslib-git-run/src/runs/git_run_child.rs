use crate::{
    git_abandon, git_joined_read, git_limit_bounds, git_run_joined, git_wait, join_before, join_given_up,
    read_all, CountedRead, GitSlot,
};
use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitLimit;
use std::ffi::OsStr;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, ExitStatus};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[cfg(test)]
#[path = "git_run_child_tests.rs"]
mod git_run_child_tests;

pub(crate) fn git_run_child<S: AsRef<OsStr>, T: Send + 'static>(
    mut child: Child,
    slot: GitSlot,
    cwd: &Path,
    args: &[S],
    input: Option<&[u8]>,
    limit: GitLimit,
    read_stdout: impl FnOnce(CountedRead<ChildStdout>) -> io::Result<T> + Send + 'static,
) -> Result<(ExitStatus, T, Vec<u8>), VcsError> {
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(git_abandon(child, slot, args));
    };
    let feeder = child.stdin.take().zip(input).map(|(stdin, bytes)| feed(stdin, bytes.to_vec()));
    let seen = Arc::new(AtomicU64::new(0));
    let stdout = CountedRead { inner: stdout, seen: Arc::clone(&seen) };
    let stderr = CountedRead { inner: stderr, seen: Arc::clone(&seen) };
    let stdout = std::thread::spawn(move || read_stdout(stdout));
    let stderr = std::thread::spawn(move || read_all(stderr));
    let until = if slot.group.session {
        join_deadline(Instant::now(), git_limit_bounds(limit))
    } else {
        None
    };
    let status = git_wait(&mut child, &slot, cwd, args, limit, &seen)?;
    let (stdout, stderr) = git_run_joined(&mut child, slot, || joined(feeder, stdout, stderr, &status, args, until))?;
    Ok((status, stdout, stderr))
}

fn join_deadline(started: Instant, bounds: Option<(Duration, Duration)>) -> Option<Instant> {
    let (_, total) = bounds?;
    started.checked_add(total)
}

fn feed(mut stdin: ChildStdin, bytes: Vec<u8>) -> JoinHandle<io::Result<()>> {
    std::thread::spawn(move || stdin.write_all(&bytes))
}

fn joined<S: AsRef<OsStr>, T>(
    feeder: Option<JoinHandle<io::Result<()>>>,
    stdout: JoinHandle<io::Result<T>>,
    stderr: JoinHandle<io::Result<Vec<u8>>>,
    status: &ExitStatus,
    args: &[S],
    until: Option<Instant>,
) -> Result<(T, Vec<u8>), VcsError> {
    if feeder.is_some_and(|feeder| join_before(feeder, until).is_none()) && join_given_up(until) {
        return Err(VcsError::Unavailable);
    }
    Ok((
        git_joined_read(stdout, "stdout", status, args, until)?,
        git_joined_read(stderr, "stderr", status, args, until)?,
    ))
}
