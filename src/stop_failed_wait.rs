//! `stop_failed_wait`: what a git call's wait does when the system cannot report git's exit: it tries to stop git, so
//! the slot is not freed before the stop is tried, and answers Failed.
//!
//! No sibling unit tests: it stops a real process, which a unit test may not start; its ZITs are
//! `stop_failed_wait_integration`'s in `src/stop_failed_wait_tests.rs`.

use super::call_scope::CallScope;
use super::git_group::GitGroup;
use super::stop_git::stop_git;
use super::VcsError;
use std::process::Child;

/// Stops `child`, a git started in `group` whose wait failed, and answers `VcsError::Failed` with no exit status:
/// git's exit is unknown, so no exit code is made up for it. Git is stopped as `stop_git` stops it: for an armed call
/// (`CallScope::armed`), and for the signing run whatever the call (`GitGroup::session`), its group when it has one,
/// else git alone (`git_stop`); for any other unarmed run git killed and waited for, either result ignored. Says on stderr, labelled with this crate, that git's exit was not reported. A git
/// killed here answers Failed and names no locks, and marks the armed call (`CallScope::note_failed_wait`) so the call
/// keeps that Failed over a stop a check finds only after the call answered (`GitVcsUnder::run`); a stop recorded
/// earlier in the call still answers Stopped.
pub(crate) fn stop_failed_wait(child: &mut Child, group: &GitGroup) -> VcsError {
    stop_git(child, group);
    eprintln!("[ccvcslib] the system did not report the exit of git (pid {}); git was stopped.", child.id());
    CallScope::note_failed_wait();
    VcsError::Failed("the system did not report git's exit; git was stopped".into())
}
