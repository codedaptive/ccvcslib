//! The bounded wait of a git call: how long a child may take before it is given up on.
//!

use crate::BoundedWait;
use crate::CallScope;
use ccvcslib_text::child_is_working;
use crate::GitGroup;
use crate::git_stop;
use crate::read_child_activity;
use crate::stop_failed_wait;
use crate::stop_git;
use ccvcslib_data::{FiredBound, VcsError};
use std::process::Child;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(2);

pub fn wait_bounded(
    child: &mut Child,
    group: &GitGroup,
    stall: Duration,
    cap: Duration,
    output: &AtomicU64,
) -> BoundedWait {
    let started = Instant::now();
    let mut working_at = started;
    let mut cpu = None;
    let mut output_before = output.load(Ordering::Relaxed);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return BoundedWait::Ended(Ok(status)),
            Ok(None) => {
                if CallScope::check().is_some() {
                    git_stop(child, group);
                    return BoundedWait::Ended(Err(VcsError::Unavailable));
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
                if now.duration_since(working_at) >= stall {
                    stop_git(child, group);
                    return BoundedWait::GaveUp(FiredBound::Stall(stall));
                }
                if now.duration_since(started) >= cap {
                    stop_git(child, group);
                    return BoundedWait::GaveUp(FiredBound::Cap(cap));
                }
                std::thread::sleep(POLL);
            }
            Err(_) => return BoundedWait::Ended(Err(stop_failed_wait(child, group))),
        }
    }
}
