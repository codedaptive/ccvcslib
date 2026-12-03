//! `stop_failed_wait`: what a git call's wait does when the system cannot report git's exit: it tries to stop git, so
//! the slot is not freed before the stop is tried, and answers Failed.
//!
//! No sibling unit tests: it stops a real process, which a unit test may not start; its ZITs are
//! `stop_failed_wait_integration`'s in `src/stop_failed_wait_tests.rs`.

use super::call_scope::CallScope;
use super::git_group::GitGroup;
use super::git_stop::git_stop;
use super::VcsError;
use std::process::Child;

/// Stops `child`, a git started in `group` whose wait failed, and answers `VcsError::Failed` with no exit status:
/// git's exit is unknown, so no exit code is made up for it. An armed call (`CallScope::armed`) stops git with its
/// group (`git_stop`); an unarmed one kills git and waits for it, either result ignored. Says on stderr, labelled with
/// this crate, that git's exit was not reported. A git killed here answers Failed and names no locks, and marks the
/// armed call (`CallScope::note_failed_wait`) so the call keeps that Failed over a stop a check finds only after the
/// call answered (`GitVcsUnder::run`); a stop recorded earlier in the call still answers Stopped.
pub(crate) fn stop_failed_wait(child: &mut Child, group: &GitGroup) -> VcsError {
    if CallScope::armed() {
        git_stop(child, group);
    } else {
        let _ = child.kill();
        let _ = child.wait();
    }
    eprintln!("[ccvcslib] the system did not report the exit of git (pid {}); git was stopped.", child.id());
    CallScope::note_failed_wait();
    VcsError::Failed("the system did not report git's exit; git was stopped".into())
}
