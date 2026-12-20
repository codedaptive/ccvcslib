use super::CallControl;
use std::time::Duration;

impl CallControl {
    #[doc(hidden)]
    pub fn deadline_after(&self) -> Option<Duration> {
        self.deadline
    }
}
