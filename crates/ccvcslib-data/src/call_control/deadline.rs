//! `CallControl::deadline`: the builder that sets a call's deadline.
//!

use super::CallControl;
use std::time::Duration;

impl CallControl {
    /// Stops the call once `after` has passed since the method was called; zero stops it before anything runs.
    pub fn deadline(mut self, after: Duration) -> Self {
        self.deadline = Some(after);
        self
    }
}
