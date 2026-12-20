//! `CancelHandle::new`: a handle not yet cancelled.
//!

use super::CancelHandle;

impl CancelHandle {
    /// A handle not yet cancelled.
    pub fn new() -> Self {
        Self::default()
    }
}
