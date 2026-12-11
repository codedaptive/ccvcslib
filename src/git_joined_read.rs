//! `git_joined_read`: what one pipe thread of a run (`git_run_child`, `git_run_counted`) read, joined after git
//! exits.
//!
//! No sibling unit tests: it joins a thread reading a running git's pipe, which a unit test may not start. The Failed
//! it answers is tested in `src/git_read_failure_tests.rs` (`git_read_failure`) and whether a join was given up in
//! `src/join_given_up_tests.rs` (`join_given_up`); the split between them is not tested alone, only in the runs of
//! `git_run_integration`'s in `src/git_run_tests.rs` and `git_run_signing_integration`'s in
//! `src/git_run_signing_tests.rs`.

use super::git_read_failure::git_read_failure;
use super::join_before::join_before;
use super::join_given_up::join_given_up;
use super::VcsError;
use std::ffi::OsStr;
use std::process::ExitStatus;
use std::thread::JoinHandle;
use std::time::Instant;

/// What `reader`, the thread reading git's `stream` for the git run with `args` that ended with `status`, read,
/// joined with `join_before` by `until` (Some for the signing run, whose signer may hold a pipe after git exits:
/// section 27, step 6). Unavailable when the call is stopped, or `until` has come, first (`join_given_up`), which
/// `GitVcsUnder::run` answers as Stopped for a stop (checked before a panic is assumed, so only a panic is Failed);
/// `git_read_failure`'s Failed when the read failed or the reader panicked.
pub(crate) fn git_joined_read<T, S: AsRef<OsStr>>(
    reader: JoinHandle<std::io::Result<T>>,
    stream: &str,
    status: &ExitStatus,
    args: &[S],
    until: Option<Instant>,
) -> Result<T, VcsError> {
    match join_before(reader, until) {
        Some(Ok(value)) => Ok(value),
        Some(Err(error)) => Err(git_read_failure(stream, Some(&error), status, args)),
        None if join_given_up(until) => Err(VcsError::Unavailable),
        None => Err(git_read_failure(stream, None, status, args)),
    }
}
