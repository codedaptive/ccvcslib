use super::CallControl;
use std::time::Duration;

impl CallControl {
    #[doc(hidden)]
    pub fn git_limits(&self) -> (Option<Duration>, Option<Duration>) {
        (self.stuck_limit, self.total_limit)
    }
}
