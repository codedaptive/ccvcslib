//! `CallControl`: the deadline and cancellation handle a call runs under. Each builder sits in its own child
//! module in `call_control/`.

use crate::CancelHandle;
use std::time::Duration;

mod cancel;
mod cancel_handle;
mod deadline;
mod deadline_after;

/// A call's deadline and cancellation handle. `CallControl::default()` has neither: the call behaves as `GitVcs`'s
/// does. Each builder replaces an earlier setting of the same kind.
#[derive(Debug, Clone, Default)]
pub struct CallControl {
    pub(crate) deadline: Option<Duration>,
    pub(crate) cancel: Option<CancelHandle>,
}
