use super::{CallScope, ARMED};
use std::time::Duration;

impl CallScope {
    pub(crate) fn git_limits() -> (Option<Duration>, Option<Duration>) {
        ARMED.with(|cell| cell.borrow().as_ref().map_or((None, None), |armed| armed.git_limits))
    }
}
