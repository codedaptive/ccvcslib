//! `git_run_child`: a spawned git run to its end, both pipes drained, stdin fed or closed, its exit and both outputs
//! answered, for a run whose slot the caller took (`git_run_output`) or that holds none.
//!
//! No sibling unit tests: it waits on a running git, which a unit test may not; its ZITs are the readers over
//! `git_run_output`, `git_run`'s in `src/git_run_tests.rs`, and the commit's in `tests/vcs/git_vcs_commit_writes.rs`.

use super::git_abandon::git_abandon;
use super::git_limit::GitLimit;
use super::git_slot::GitSlot;
use super::git_wait::git_wait;
use std::ffi::OsStr;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Output};
use std::thread::JoinHandle;

/// Runs `child`, the `git <args>` started in `cwd`, to its end, `slot` given back when `git_wait` returns. When
/// `input` is Some it is written to git's stdin on a thread of its own and the pipe closed after it, a write error
/// ignored (git's exit decides the answer). Stdout and stderr are each read on a thread, so a chatty git cannot fill
/// either pipe and stall while this thread waits for its exit. `limit` sets `git_wait`'s wait. Some with git's exit
/// status, stdout and stderr whatever the exit; None when a pipe cannot be read (`git_abandon` then kills git, waits
/// for it and gives back its slot), `git_wait` answers None, or a reader thread fails.
pub(crate) fn git_run_child<S: AsRef<OsStr>>(
    mut child: Child,
    slot: GitSlot,
    cwd: &Path,
    args: &[S],
    input: Option<&[u8]>,
    limit: GitLimit,
) -> Option<Output> {
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        git_abandon(child, slot);
        return None;
    };
    let feeder = child.stdin.take().zip(input).map(|(stdin, bytes)| feed(stdin, bytes.to_vec()));
    let (stdout, stderr) = (drain(stdout), drain(stderr));
    let status = git_wait(&mut child, slot, cwd, args, limit);
    if let Some(feeder) = feeder {
        // Its write result is not read: a git that stopped reading has an exit that says why.
        let _ = feeder.join();
    }
    Some(Output { status: status?, stdout: joined(stdout)?, stderr: joined(stderr)? })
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

/// The bytes a `drain` thread read, or None when it panicked or the read failed.
fn joined(reader: JoinHandle<std::io::Result<Vec<u8>>>) -> Option<Vec<u8>> {
    reader.join().ok()?.ok()
}
