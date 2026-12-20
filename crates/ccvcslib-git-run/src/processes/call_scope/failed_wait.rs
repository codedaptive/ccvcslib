//! `CallScope::failed_wait`: whether the armed call was marked by `note_failed_wait`.
//!

use super::{CallScope, ARMED};

impl CallScope {
    /// Whether the call armed on this thread was marked by `note_failed_wait`; false when nothing is armed.
    pub fn failed_wait() -> bool {
        ARMED.with(|cell| cell.borrow().as_ref().is_some_and(|armed| armed.failed_wait))
    }
}
