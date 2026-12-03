//! `CancelHandle::cancel`: setting the flag every clone shares.
//!
//! No sibling unit tests: `CancelHandle`'s methods are tested together in `src/cancel_handle_tests.rs`.

use super::CancelHandle;
use std::sync::atomic::Ordering;

impl CancelHandle {
    /// Cancels every call given this handle or a clone of it; safe from any thread, any number of times.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}
