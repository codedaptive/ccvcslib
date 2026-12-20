//! `CallScope::armed`: whether the armed call has a deadline or a handle.
//!

use super::{CallScope, ARMED};

impl CallScope {
    /// Whether the call armed on this thread has a deadline or a handle; when it has neither, waits block as before.
    pub fn armed() -> bool {
        ARMED.with(|cell| {
            cell.borrow().as_ref().is_some_and(|armed| armed.deadline_at.is_some() || armed.cancel.is_some())
        })
    }
}
