//! `CancelHandle::is_cancelled`: reading the flag every clone shares.
//!

use super::CancelHandle;
use std::sync::atomic::Ordering;

impl CancelHandle {
    /// Whether `cancel` has been called on this handle or a clone of it.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}
