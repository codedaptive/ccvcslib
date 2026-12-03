//! `CallScope::armed`: whether the armed call has a deadline or a handle.
//!
//! No sibling unit tests: `CallScope`'s methods are tested together in `src/call_scope_tests.rs`.

use super::{CallScope, ARMED};

impl CallScope {
    /// Whether the call armed on this thread has a deadline or a handle; when it has neither, waits block as before.
    pub(crate) fn armed() -> bool {
        ARMED.with(|cell| {
            cell.borrow().as_ref().is_some_and(|armed| armed.deadline_at.is_some() || armed.cancel.is_some())
        })
    }
}
