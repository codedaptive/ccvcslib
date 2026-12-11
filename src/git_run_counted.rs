//! `git_run_counted`, one of the crate's two runs over `git_spawn` (the other is `git_run_output`): `git <args>` in a
//! directory with stdout counted in characters as it arrives, never held whole.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZIT is `listing_size`'s in
//! `tests/vcs/git_vcs_tree_and_misc_reads.rs`.

use super::git_abandon::git_abandon;
use super::git_joined_read::git_joined_read;
use super::git_limit::GitLimit;
use super::git_run_joined::git_run_joined;
use super::git_spawn::git_spawn;
use super::git_wait::git_wait;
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
/// by `git_joined_read` with no limit under `git_run_joined`, which says how long the slot is held and stops the git's
/// group when an armed call is stopped before they end (the readers are then left to end on their own). Git's exit
/// status,
/// stdout's character count and stderr whatever the exit; `git_wait`'s error when it answers one (Failed when the wait
/// failed and git was stopped; Unavailable when the call was stopped or a bounded wait gave up: the answer then comes
/// at once, the readers left unjoined); `git_spawn`'s error when it answers one (NotAWorkingCopy when `cwd` does not
/// exist or is not a folder; Failed when git cannot be started; Unavailable when there is no git or the call is stopped
/// before git starts; Stopped when the call stops before a try to start git (`start_retry` checks before each try));
/// Failed when a pipe cannot be read or a reader fails or panics (`git_read_failure`: the read error's words, no OS
/// error), or when the pipes were not made (`git_abandon` then stops git, waits for it and gives back its slot);
/// Unavailable when the call is stopped while they are joined (which `GitVcsUnder::run` answers as Stopped).
pub(crate) fn git_run_counted(
    cwd: &Path,
    args: &[&str],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    limit: GitLimit,
) -> Result<(ExitStatus, u64, Vec<u8>), VcsError> {
    let (mut child, slot) = git_spawn(cwd, args, policy, env, Stdio::null())?;
    let (Some(stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(git_abandon(child, slot, args));
    };
    let counter = std::thread::spawn(move || count(stdout));
    let errors = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).map(|_| bytes)
    });
    let status = git_wait(&mut child, &slot, cwd, args, limit)?;
    let (characters, stderr) = git_run_joined(&mut child, slot, || joined(counter, errors, &status, args))?;
    Ok((status, characters, stderr))
}

/// What `counter` and `errors` read, each joined by `git_joined_read` with no limit (`until` None, so
/// `join_unless_stopped`), for the git run with `args` that ended with `status`.
fn joined(
    counter: JoinHandle<std::io::Result<u64>>,
    errors: JoinHandle<std::io::Result<Vec<u8>>>,
    status: &ExitStatus,
    args: &[&str],
) -> Result<(u64, Vec<u8>), VcsError> {
    Ok((
        git_joined_read(counter, "stdout", status, args, None)?,
        git_joined_read(errors, "stderr", status, args, None)?,
    ))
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
