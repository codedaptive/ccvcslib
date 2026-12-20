//! `CallScope`: the guard that arms the current thread with one call's deadline and cancellation handle.
//!
//! The armed call lives in a thread-local because every spawn and wait a question makes runs on the thread that asked
//! it, so the waits read it there without each run taking the control as an argument. The same place holds the lock
//! paths its stopped runs left and whether a failed wait stopped one of its gits, which the runs note there and
//! `GitVcsUnder::run` reads back.
//! Each method and `Drop` sits in its own child module in `call_scope/`, so they reach the thread-local `ARMED` and
//! its `Armed` without widening them.

use ccvcslib_data::{CancelHandle, Stop};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::time::Instant;

mod armed;
mod check;
mod drop;
mod enter;
mod failed_wait;
mod locks_left;
mod note_failed_wait;
mod note_locks_left;
mod stopped;

/// One call's deadline and handle as armed on a thread, the first stop a check found, the lock paths its stopped
/// runs left behind, and whether one of its gits was stopped after a failed wait.
struct Armed {
    /// `None` when there is no deadline, or when it is too far off for an `Instant` (never reached).
    deadline_at: Option<Instant>,
    cancel: Option<CancelHandle>,
    stop: Option<Stop>,
    locks_left: Vec<PathBuf>,
    failed_wait: bool,
}

thread_local! {
    static ARMED: RefCell<Option<Armed>> = const { RefCell::new(None) };
}

/// Arms the current thread with a call's control while it lives; dropping it restores the call armed before.
/// It is not `Send`: it must be dropped on the thread it armed.
pub struct CallScope {
    previous: Option<Armed>,
    _not_send: PhantomData<*const ()>,
}
