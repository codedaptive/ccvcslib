//! `CallControl`: the deadline and cancellation handle a call runs under.

use super::CancelHandle;
use std::time::Duration;

/// A call's deadline and cancellation handle. `CallControl::default()` has neither: the call behaves as `GitVcs`'s
/// does. Each builder replaces an earlier setting of the same kind.
#[derive(Debug, Clone, Default)]
pub struct CallControl {
    pub(crate) deadline: Option<Duration>,
    pub(crate) cancel: Option<CancelHandle>,
}

impl CallControl {
    /// Stops the call once `after` has passed since the method was called; zero stops it before anything runs.
    pub fn deadline(mut self, after: Duration) -> Self {
        self.deadline = Some(after);
        self
    }

    /// Stops the call once `handle`, or any clone of it, is cancelled; the control keeps a clone of `handle`.
    pub fn cancel(mut self, handle: &CancelHandle) -> Self {
        self.cancel = Some(handle.clone());
        self
    }
}
