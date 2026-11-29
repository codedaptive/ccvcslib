//! `git_run_output`, one of the crate's two runs over `git_spawn` (the other is `git_run_counted`): `git <args>` in a
//! directory, bounded or not, both pipes drained, stdin given or closed, its exit and both outputs answered.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are the readers over it, `git_run`'s in
//! `src/git_run_tests.rs`, and the commit's in `tests/vcs/git_vcs_commit_writes.rs`.

use super::git_abandon::git_abandon;
use super::git_limit::GitLimit;
use super::git_spawn::git_spawn;
use super::git_wait::git_wait;
use super::GitEnvPolicy;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{ChildStdin, Output, Stdio};
use std::thread::JoinHandle;

/// Runs `git_spawn`'s `git <args>` in `cwd` under `policy` with this run's `env`, its slot taken before the spawn and
/// given back when `git_wait` returns. Stdin is closed when `input` is None; otherwise `input` is written to it on a
/// thread of its own and the pipe closed after it, a write error ignored (git's exit decides the answer). Stdout and
/// stderr are each read on a thread, so a chatty git cannot fill either pipe and stall while this thread waits for its
/// exit. `limit` sets `git_wait`'s wait. Some with git's exit status,
/// stdout and stderr whatever the exit; None when `git_spawn` answers None (no git, or git cannot be spawned), a pipe
/// cannot be read (`git_abandon` then kills git, waits for it and gives back its slot), or `git_wait` answers
/// None.
pub(crate) fn git_run_output(
    cwd: &Path,
    args: &[&str],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    input: Option<&[u8]>,
    limit: GitLimit,
) -> Option<Output> {
    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::null() };
    let (mut child, slot) = git_spawn(cwd, args, policy, env, stdin)?;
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
