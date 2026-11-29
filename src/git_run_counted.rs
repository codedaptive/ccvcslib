//! `git_run_counted`, one of the crate's two runs over `git_spawn` (the other is `git_run_output`): `git <args>` in a
//! directory with stdout counted in characters as it arrives, never held whole.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZIT is `listing_size`'s in
//! `tests/vcs/git_vcs_tree_and_misc_reads.rs`.

use super::git_abandon::git_abandon;
use super::git_limit::GitLimit;
use super::git_spawn::git_spawn;
use super::git_wait::git_wait;
use super::utf8_character_count::utf8_character_count;
use super::GitEnvPolicy;
use std::io::{ErrorKind, Read};
use std::path::Path;
use std::process::{ChildStdout, ExitStatus, Stdio};

/// How much of stdout one read takes before it is counted and dropped.
const CHUNK: usize = 64 * 1024;

/// Runs `git_spawn`'s `git <args>` in `cwd` under `policy` with this run's `env`, stdin closed, its slot taken before
/// the spawn and given back when `git_wait` returns. Stdout is read on a thread in chunks of at most `CHUNK` bytes,
/// each counted by `utf8_character_count` and dropped; stderr is read whole on a thread of its own, so neither pipe can
/// fill and stall git while this thread waits for its exit. `limit` sets `git_wait`'s wait. Some with git's exit
/// status, stdout's character count and stderr whatever the exit; None when `git_spawn` answers None (no git, or git
/// cannot be spawned), a pipe cannot be read (`git_abandon` then kills git, waits for it and gives back its slot), or
/// `git_wait` answers None.
pub(crate) fn git_run_counted(
    cwd: &Path,
    args: &[&str],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    limit: GitLimit,
) -> Option<(ExitStatus, u64, Vec<u8>)> {
    let (mut child, slot) = git_spawn(cwd, args, policy, env, Stdio::null())?;
    let (Some(stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
        git_abandon(child, slot);
        return None;
    };
    let counter = std::thread::spawn(move || count(stdout));
    let errors = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).map(|_| bytes)
    });
    let status = git_wait(&mut child, slot, cwd, args, limit)?;
    Some((status, counter.join().ok()?.ok()?, errors.join().ok()?.ok()?))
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
