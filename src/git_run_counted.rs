//! `git_run_counted`, one of the crate's two runs over `git_spawn` (the other is `git_run_output`): `git <args>` in a
//! directory with stdout counted in characters as it arrives, never held whole.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZIT is `listing_size`'s in
//! `tests/vcs/git_vcs_tree_and_misc_reads.rs`.

use super::counted_read::CountedRead;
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
use std::process::{ExitStatus, Stdio};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::thread::JoinHandle;

const CHUNK: usize = 64 * 1024;

pub(crate) fn git_run_counted(
    cwd: &Path,
    args: &[&str],
    policy: GitEnvPolicy,
    env: &[(&str, Option<&str>)],
    limit: GitLimit,
) -> Result<(ExitStatus, u64, Vec<u8>), VcsError> {
    let (mut child, slot) = git_spawn(cwd, args, policy, env, Stdio::null())?;
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(git_abandon(child, slot, args));
    };
    let seen = Arc::new(AtomicU64::new(0));
    let stdout = CountedRead { inner: stdout, seen: Arc::clone(&seen) };
    let mut stderr = CountedRead { inner: stderr, seen: Arc::clone(&seen) };
    let counter = std::thread::spawn(move || count(stdout));
    let errors = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).map(|_| bytes)
    });
    let status = git_wait(&mut child, &slot, cwd, args, limit, &seen)?;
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

fn count(mut pipe: impl Read) -> std::io::Result<u64> {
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
