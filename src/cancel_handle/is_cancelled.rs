//! `CancelHandle::is_cancelled`: reading the flag every clone shares.
//!
//! No sibling unit tests: `CancelHandle`'s methods are tested together in `src/cancel_handle_tests.rs`.

use super::CancelHandle;
use std::sync::atomic::Ordering;

impl CancelHandle {
    /// Whether `cancel` has been called on this handle or a clone of it.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}
