//! `wait_until_stopped`: the unlimited wait of a git call, ended early when the call is stopped or the wait fails.
//!
//! No sibling unit tests: it waits on a running process, which a unit test may not start; its ZITs are
//! `git_stop_integration`'s in `src/git_stop_tests.rs` and `wait_until_stopped_integration`'s in
//! `src/wait_until_stopped_tests.rs`.

use super::call_scope::CallScope;
use super::git_group::GitGroup;
use super::git_stop::git_stop;
use super::stop_failed_wait::stop_failed_wait;
use super::VcsError;
use std::process::{Child, ExitStatus};
use std::time::Duration;

/// How often a running child is looked at while the call armed on this thread can be stopped; the spec asks for the
/// deadline and the handle to be checked at least every 50 ms.
const POLL: Duration = Duration::from_millis(20);

/// The exit status of `child`, a git started in `group`, however long it runs. With no deadline or handle armed on
/// this thread (`CallScope::armed`) it blocks in `wait`; otherwise it looks every `POLL` and, once `CallScope::check`
/// finds the call stopped, stops git's group when it has one, else git alone (`git_stop`), and answers Unavailable.
/// When the wait itself fails, git is stopped and the answer is `stop_failed_wait`'s Failed.
pub(crate) fn wait_until_stopped(child: &mut Child, group: &GitGroup) -> Result<ExitStatus, VcsError> {
    if !CallScope::armed() {
        return child.wait().map_err(|_| stop_failed_wait(child, group));
    }
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {}
            Err(_) => return Err(stop_failed_wait(child, group)),
        }
        if CallScope::check().is_some() {
            git_stop(child, group);
            return Err(VcsError::Unavailable);
        }
        std::thread::sleep(POLL);
    }
}
