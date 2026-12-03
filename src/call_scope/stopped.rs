//! `CallScope::stopped`: the stop already recorded on the armed call.
//!
//! No sibling unit tests: `CallScope`'s methods are tested together in `src/call_scope_tests.rs`.

use super::{CallScope, ARMED};
use crate::Stop;

impl CallScope {
    /// The stop a check recorded on the call armed on this thread, or `None` when nothing is armed; reads no clock.
    pub(crate) fn stopped() -> Option<Stop> {
        ARMED.with(|cell| cell.borrow().as_ref().and_then(|armed| armed.stop))
    }
}
