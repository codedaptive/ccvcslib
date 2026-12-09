//! `VcsFailure::new`: a failure from its words and exit status.

use super::VcsFailure;

impl VcsFailure {
    /// The failure with `message` and `exit_status`, no args and no signal: for callers and tests that make one.
    pub fn new(message: impl Into<String>, exit_status: Option<i32>) -> Self {
        VcsFailure { message: message.into(), exit_status, args: Vec::new(), signal: None }
    }
}
