//! `git_run_counted`, one of the crate's two runs over `git_spawn` (the other is `git_run_output`): `git <args>` in a
//! directory with stdout counted in characters as it arrives, never held whole.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZIT is `listing_size`'s in
//! `tests/vcs/git_vcs_tree_and_misc_reads.rs`.

use super::git_abandon::git_abandon;
use super::git_limit::GitLimit;
use super::git_run_joined::git_run_joined;
use super::git_spawn::git_spawn;
use super::git_wait::git_wait;
use super::join_unless_stopped::join_unless_stopped;
use super::utf8_character_count::utf8_character_count;
use super::{GitEnvPolicy, VcsError};
use std::io::{ErrorKind, Read};
use std::path::Path;
use std::process::{ChildStdout, ExitStatus, Stdio};
use std::thread::JoinHandle;

/// How much of stdout one read takes before it is counted and dropped.
const CHUNK: usize = 64 * 1024;

/// Runs `git_spawn`'s `git <args>` in `cwd` under `policy` with this run's `env`, stdin closed, its slot taken before
/// the spawn and held while git runs. Stdout is read on a thread in chunks of at most `CHUNK` bytes, each counted by
/// `utf8_character_count` and dropped; stderr is read whole on a thread of its own, so neither pipe can fill and stall
/// git while this thread waits for its exit. `limit` sets `git_wait`'s wait. After git exits, the readers are joined
/// with `join_unless_stopped` under `git_run_joined`, which says how long the slot is held and stops the git's group
/// when an armed call is stopped before they end (the readers are then left to end on their own). Git's exit status,
/// stdout's character count and stderr whatever the exit; `git_wait`'s error when it answers one (Failed when the wait
/// failed and git was stopped; Unavailable when the call was stopped or a bounded wait gave up: the answer then comes
/// at once, the readers left unjoined); `git_spawn`'s error when it answers one (NotAWorkingCopy when `cwd` does not
/// exist or is not a folder; Unavailable when there is no git, git cannot be spawned, or the call is stopped before
/// git starts); Unavailable when a pipe cannot be read (`git_abandon` then stops git, waits for it and gives
/// back its slot), the call is stopped while they are joined, or a reader fails.
pub(crate) fn git_run_counted(
    cwd: &Path,
    args: &[&str],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    limit: GitLimit,
) -> Result<(ExitStatus, u64, Vec<u8>), VcsError> {
    let (mut child, slot) = git_spawn(cwd, args, policy, env, Stdio::null())?;
    let (Some(stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
        git_abandon(child, slot);
        return Err(VcsError::Unavailable);
    };
    let counter = std::thread::spawn(move || count(stdout));
    let errors = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).map(|_| bytes)
    });
    let status = git_wait(&mut child, &slot, cwd, args, limit)?;
    let (characters, stderr) = git_run_joined(&mut child, slot, || joined(counter, errors))?;
    Ok((status, characters, stderr))
}

/// What `counter` and `errors` read, each joined with `join_unless_stopped`; None when the call is stopped before they
/// end, or either panicked or its read failed.
fn joined(
    counter: JoinHandle<std::io::Result<u64>>,
    errors: JoinHandle<std::io::Result<Vec<u8>>>,
) -> Option<(u64, Vec<u8>)> {
    Some((join_unless_stopped(counter)?.ok()?, join_unless_stopped(errors)?.ok()?))
}

/// The characters `pipe` carries up to its end, read a chunk at a time; a read interrupted by a signal is retried.
fn count(mut pipe: ChildStdout) -> std::io::Result<u64> {
    let mut chunk = vec![0; CHUNK];
    let mut total = 0;
    loop {
        match pipe.read(&mut chunk) {
            Ok(0) => return Ok(total),
            Ok(read) => total += utf8_character_count(&chunk[..read]),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}
