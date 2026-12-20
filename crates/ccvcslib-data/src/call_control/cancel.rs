//! `CallControl::cancel`: the builder that gives a call a cancellation handle.
//!

use super::CallControl;
use crate::CancelHandle;

impl CallControl {
    /// Stops the call once `handle`, or any clone of it, is cancelled; the control keeps a clone of `handle`.
    pub fn cancel(mut self, handle: &CancelHandle) -> Self {
        self.cancel = Some(handle.clone());
        self
    }
}
