//! `CallScope::note_failed_wait`: marking the armed call as having had a git stopped after a failed wait.
//!

use super::{CallScope, ARMED};

impl CallScope {
    /// Marks the call armed on this thread as having had a git stopped after a failed wait; nothing when nothing is
    /// armed.
    pub fn note_failed_wait() {
        ARMED.with(|cell| {
            if let Some(armed) = cell.borrow_mut().as_mut() {
                armed.failed_wait = true;
            }
        });
    }
}
