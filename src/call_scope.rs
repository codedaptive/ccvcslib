//! `CallScope`: the guard that arms the current thread with one call's deadline and cancellation handle.
//!
//! The armed call lives in a thread-local because every spawn and wait a question makes runs on the thread that asked
//! it, so the waits read it there without each run taking the control as an argument. The same place holds the lock
//! paths its stopped runs left and whether a failed wait stopped one of its gits, which the runs note there and
//! `GitVcsUnder::run` reads back.
//! Its methods stay in one impl block with the struct, against small-files rule 1: they all read or write the
//! thread-local `ARMED` and its `Armed`.

use super::{CallControl, CancelHandle, Stop};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::time::Instant;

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
pub(crate) struct CallScope {
    previous: Option<Armed>,
    _not_send: PhantomData<*const ()>,
}

impl CallScope {
    /// Arms this thread with `control`, its deadline counted from now, and no stop yet.
    pub(crate) fn enter(control: &CallControl) -> CallScope {
        let armed = Armed {
            deadline_at: control.deadline.and_then(|after| Instant::now().checked_add(after)),
            cancel: control.cancel.clone(),
            stop: None,
            locks_left: Vec::new(),
            failed_wait: false,
        };
        CallScope { previous: ARMED.with(|cell| cell.replace(Some(armed))), _not_send: PhantomData }
    }

    /// The stop a check recorded on the call armed on this thread, or `None` when nothing is armed; reads no clock.
    pub(crate) fn stopped() -> Option<Stop> {
        ARMED.with(|cell| cell.borrow().as_ref().and_then(|armed| armed.stop))
    }

    /// Adds `paths` to the lock paths the call armed on this thread names, each once; nothing when nothing is armed.
    pub(crate) fn note_locks_left(paths: impl IntoIterator<Item = PathBuf>) {
        ARMED.with(|cell| {
            let mut slot = cell.borrow_mut();
            let Some(armed) = slot.as_mut() else { return };
            for path in paths {
                if !armed.locks_left.contains(&path) {
                    armed.locks_left.push(path);
                }
            }
        });
    }

    /// The lock paths noted on the call this scope armed, in the order they were first noted.
    pub(crate) fn locks_left(&self) -> Vec<PathBuf> {
        ARMED.with(|cell| cell.borrow().as_ref().map(|armed| armed.locks_left.clone()).unwrap_or_default())
    }

    /// Marks the call armed on this thread as having had a git stopped after a failed wait; nothing when nothing is
    /// armed.
    pub(crate) fn note_failed_wait() {
        ARMED.with(|cell| {
            if let Some(armed) = cell.borrow_mut().as_mut() {
                armed.failed_wait = true;
            }
        });
    }

    /// Whether the call armed on this thread was marked by `note_failed_wait`; false when nothing is armed.
    pub(crate) fn failed_wait() -> bool {
        ARMED.with(|cell| cell.borrow().as_ref().is_some_and(|armed| armed.failed_wait))
    }

    /// The stop of the call armed on this thread, or `None` when nothing is armed or it may go on. The first stop
    /// found is recorded, so every later check answers the same stop and a call that makes several runs starts no
    /// further run. A cancelled handle wins over a passed deadline.
    pub(crate) fn check() -> Option<Stop> {
        ARMED.with(|cell| {
            let mut slot = cell.borrow_mut();
            let armed = slot.as_mut()?;
            if armed.stop.is_none() {
                armed.stop = if armed.cancel.as_ref().is_some_and(CancelHandle::is_cancelled) {
                    Some(Stop::Cancelled)
                } else if armed.deadline_at.is_some_and(|at| Instant::now() >= at) {
                    Some(Stop::DeadlinePassed)
                } else {
                    None
                };
            }
            armed.stop
        })
    }

    /// Whether the call armed on this thread has a deadline or a handle; when it has neither, waits block as before.
    pub(crate) fn armed() -> bool {
        ARMED.with(|cell| {
            cell.borrow().as_ref().is_some_and(|armed| armed.deadline_at.is_some() || armed.cancel.is_some())
        })
    }
}

impl Drop for CallScope {
    fn drop(&mut self) {
        let previous = self.previous.take();
        ARMED.with(|cell| *cell.borrow_mut() = previous);
    }
}
