//! `CallControl::cancel`: the builder that gives a call a cancellation handle.
//!
//! No sibling unit tests: `CallControl`'s builders are tested together in `src/call_control_tests.rs`.

use super::CallControl;
use crate::CancelHandle;

impl CallControl {
    /// Stops the call once `handle`, or any clone of it, is cancelled; the control keeps a clone of `handle`.
    pub fn cancel(mut self, handle: &CancelHandle) -> Self {
        self.cancel = Some(handle.clone());
        self
    }
}
