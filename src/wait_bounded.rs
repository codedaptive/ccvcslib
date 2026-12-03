//! The bounded wait of a git call: how long a child may take before it is given up on.
//!
//! Its ZITs are `wait_bounded_integration`'s in `src/wait_bounded_tests.rs`.

use super::call_scope::CallScope;
use super::git_group::GitGroup;
use super::git_stop::git_stop;
use super::read_child_activity;
use super::stop_failed_wait::stop_failed_wait;
use super::VcsError;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

/// How often a running child is checked for exit. Short against the usual few milliseconds of `rev-parse`.
const POLL: Duration = Duration::from_millis(2);

/// The exit status of `child`, a git started in `group`, or Unavailable when it is given up on (it is then killed and
/// reaped): when it has been stuck for `stall`, or has run for `cap` in all. Each look also asks `CallScope::check`
/// whether the call is stopped; when it is, git is stopped with its group (`git_stop`) and the answer is Unavailable.
/// When the wait itself fails, git is stopped and the answer is `stop_failed_wait`'s Failed.
///
/// Stuck means waiting on something: read as not ready to run, and no CPU used since the last look. A child
/// the machine is too busy to schedule (every process of a reniced test run starved by a full load) is ready
/// to run, and a live child the kernel will not describe is not known to wait, so both are waited for until
/// `cap`. A git killed for the machine being busy gives no answer, which its callers read as "not in git", so
/// a session would answer a path inside its repository as outside. Where the platform has no reading, every
/// child reads as stuck, so there `stall` bounds wall time.
pub(crate) fn wait_bounded(
    child: &mut Child,
    group: &GitGroup,
    stall: Duration,
    cap: Duration,
) -> Result<ExitStatus, VcsError> {
    let started = Instant::now();
    let mut working_at = started;
    let mut cpu = None;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {
                if CallScope::check().is_some() {
                    git_stop(child, group);
                    return Err(VcsError::Unavailable);
                }
                let now = Instant::now();
                match read_child_activity(child.id()) {
                    Some(seen) => {
                        if seen.runnable || cpu.is_some_and(|before| seen.cpu > before) {
                            working_at = now;
                        }
                        cpu = Some(seen.cpu);
                    }
                    None => working_at = now,
                }
                if now.duration_since(working_at) < stall && now.duration_since(started) < cap {
                    std::thread::sleep(POLL);
                    continue;
                }
            }
            Err(_) => return Err(stop_failed_wait(child, group)),
        }
        let _ = child.kill();
        let _ = child.wait();
        return Err(VcsError::Unavailable);
    }
}
