//! `join_before`: how the runs (`git_run_child`, `git_joined_read`) join a reader or feeder thread after their git
//! has exited: by the signing run's total limit when they have one (section 27, step 6), else as
//! `join_unless_stopped` does; given up either way when the call is stopped.
//!
//! Its tests are the `join_before_integration` module in `src/join_before_tests.rs`.

use super::join_given_up::join_given_up;
use super::join_unless_stopped::join_unless_stopped;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How often an unfinished thread is looked at: the same as `join_unless_stopped`'s, well inside the 50 ms the spec
/// gives a call to notice its deadline or handle.
const POLL: Duration = Duration::from_millis(2);

/// What `handle`'s thread returned once it has finished, None when it panicked. With `until` None, exactly
/// `join_unless_stopped(handle)`. With `until` Some, None as soon as `until` has come or `CallScope::check` finds the
/// call armed on this thread stopped, the thread left unjoined to end on its own.
pub(crate) fn join_before<T>(handle: JoinHandle<T>, until: Option<Instant>) -> Option<T> {
    let Some(until) = until else {
        return join_unless_stopped(handle);
    };
    loop {
        if handle.is_finished() {
            return handle.join().ok();
        }
        if join_given_up(Some(until)) {
            return None;
        }
        std::thread::sleep(POLL);
    }
}
