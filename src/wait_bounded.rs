//! The bounded wait of a git call: how long a child may take before it is given up on.
//!
//! Its ZITs are `wait_bounded_integration`'s in `src/wait_bounded_tests.rs`.

use super::call_scope::CallScope;
use super::child_is_working;
use super::git_group::GitGroup;
use super::git_stop::git_stop;
use super::read_child_activity;
use super::stop_failed_wait::stop_failed_wait;
use super::stop_git::stop_git;
use super::VcsError;
use std::process::{Child, ExitStatus};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(2);

pub(crate) fn wait_bounded(
    child: &mut Child,
    group: &GitGroup,
    stall: Duration,
    cap: Duration,
    output: &AtomicU64,
) -> Result<ExitStatus, VcsError> {
    let started = Instant::now();
    let mut working_at = started;
    let mut cpu = None;
    let mut output_before = output.load(Ordering::Relaxed);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {
                if CallScope::check().is_some() {
                    git_stop(child, group);
                    return Err(VcsError::Unavailable);
                }
                let now = Instant::now();
                let seen = read_child_activity(child.id());
                let output_now = output.load(Ordering::Relaxed);
                let grew = output_now > output_before;
                output_before = output_now;
                if child_is_working(seen, cpu, grew) {
                    working_at = now;
                }
                if let Some(s) = seen {
                    cpu = Some(s.cpu);
                }
                if now.duration_since(working_at) < stall && now.duration_since(started) < cap {
                    std::thread::sleep(POLL);
                    continue;
                }
            }
            Err(_) => return Err(stop_failed_wait(child, group)),
        }
        stop_git(child, group);
        return Err(VcsError::Unavailable);
    }
}
