use super::CallControl;
use std::time::Duration;

impl CallControl {
    pub fn stuck_limit(mut self, limit: Duration) -> Self {
        self.stuck_limit = Some(limit);
        self
    }
}
