//! `CancelHandle::new`: a handle not yet cancelled.
//!
//! No sibling unit tests: `CancelHandle`'s methods are tested together in `src/cancel_handle_tests.rs`.

use super::CancelHandle;

impl CancelHandle {
    /// A handle not yet cancelled.
    pub fn new() -> Self {
        Self::default()
    }
}
