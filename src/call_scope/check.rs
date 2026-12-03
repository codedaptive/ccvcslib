//! `CallScope::check`: finding and recording the armed call's first stop.
//!
//! No sibling unit tests: `CallScope`'s methods are tested together in `src/call_scope_tests.rs`.

use super::{CallScope, ARMED};
use crate::{CancelHandle, Stop};
use std::time::Instant;

impl CallScope {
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
}
