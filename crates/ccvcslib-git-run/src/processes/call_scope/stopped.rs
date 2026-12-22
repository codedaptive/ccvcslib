//! `CallScope::stopped`: the stop already recorded on the armed call.
//!

use super::{CallScope, ARMED};
use ccvcslib_data::Stop;

impl CallScope {
    /// The stop a check recorded on the call armed on this thread, or `None` when nothing is armed; reads no clock.
    pub fn stopped() -> Option<Stop> {
        ARMED.with(|cell| cell.borrow().as_ref().and_then(|armed| armed.stop))
    }
}
