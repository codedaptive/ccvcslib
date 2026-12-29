use super::CallControl;
use std::time::Duration;

impl CallControl {
    pub fn total_limit(mut self, limit: Duration) -> Self {
        self.total_limit = Some(limit);
        self
    }
}
