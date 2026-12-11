//! `join_unless_stopped`: how `join_before` joins a run's reader or feeder thread after its git has exited when the
//! run has no total limit to join by (every run but the signing run), ended early when the call is stopped.
//!
//! Its tests are the `join_unless_stopped_integration` module in `src/join_unless_stopped_tests.rs`; its ZITs over the
//! runs are `git_stop_integration`'s in `src/git_stop_tests.rs`.

use super::call_scope::CallScope;
use std::thread::JoinHandle;
use std::time::Duration;

/// How often an unfinished thread is looked at while the call armed on this thread can be stopped: well inside the
/// 50 ms the spec gives a call to notice its deadline or handle, and a thread whose pipe has just closed is joined
/// with little delay.
const POLL: Duration = Duration::from_millis(2);

/// What `handle`'s thread returned, None when it panicked. With no deadline or handle armed on this thread
/// (`CallScope::armed`) it blocks in `join`; otherwise it joins once the thread has finished and answers None as soon
/// as `CallScope::check` finds the call stopped, the thread left unjoined to end on its own.
pub(crate) fn join_unless_stopped<T>(handle: JoinHandle<T>) -> Option<T> {
    if !CallScope::armed() {
        return handle.join().ok();
    }
    loop {
        if handle.is_finished() {
            return handle.join().ok();
        }
        if CallScope::check().is_some() {
            return None;
        }
        std::thread::sleep(POLL);
    }
}
