//! `locks_left_after`: names the lock files a stopped git run leaves in the caller's repository.

use super::call_scope::CallScope;
use std::path::PathBuf;

/// Calls `run`; when the call armed on this thread was stopped by the time `run` returns, notes on it
/// (`CallScope::note_locks_left`) each of `locks` that was absent before `run` started and is present now, in the
/// order given. With no `locks`, no deadline and no handle armed on this thread, or a stop already recorded on the
/// call before `run` starts, it only calls `run`: a run refused because its call was already stopped starts no git, so
/// no lock can be its.
///
/// It never removes or creates a file. A lock that is new since the run started may already be another git's: the
/// stopped run may have released it before the stop and another git taken it since, and removing a live git's lock
/// would break its write. So it is named for the caller, who knows whether any other git works there, to decide. A
/// run that was not stopped notes nothing: its locks are git's own.
pub(crate) fn locks_left_after<T>(locks: &[PathBuf], run: impl FnOnce() -> T) -> T {
    if locks.is_empty() || !CallScope::armed() || CallScope::stopped().is_some() {
        return run();
    }
    let absent_before: Vec<&PathBuf> = locks.iter().filter(|path| path.symlink_metadata().is_err()).collect();
    let answer = run();
    if CallScope::stopped().is_some() {
        CallScope::note_locks_left(
            absent_before.into_iter().filter(|path| path.symlink_metadata().is_ok()).cloned(),
        );
    }
    answer
}
