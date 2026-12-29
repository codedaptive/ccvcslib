use crate::CancelHandle;
use std::time::Duration;

mod cancel;
mod cancel_handle;
mod deadline;
mod deadline_after;
mod git_limits;
mod stuck_limit;
mod total_limit;
#[cfg(test)]
mod git_limits_tests;
#[cfg(test)]
mod stuck_limit_tests;
#[cfg(test)]
mod total_limit_tests;

/// A call's deadline and cancellation handle. `CallControl::default()` has neither: the call behaves as `GitVcs`'s
/// does. Each builder replaces an earlier setting of the same kind.
#[derive(Debug, Clone, Default)]
pub struct CallControl {
    pub(crate) deadline: Option<Duration>,
    pub(crate) cancel: Option<CancelHandle>,
    pub(crate) stuck_limit: Option<Duration>,
    pub(crate) total_limit: Option<Duration>,
}
