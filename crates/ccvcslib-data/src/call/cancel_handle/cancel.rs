//! `CancelHandle::cancel`: setting the flag every clone shares.
//!

use super::CancelHandle;
use std::sync::atomic::Ordering;

impl CancelHandle {
    /// Cancels every call given this handle or a clone of it; safe from any thread, any number of times.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}
