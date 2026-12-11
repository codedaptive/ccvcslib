//! `VcsFailure::new`: a failure from its words and exit status.

use super::VcsFailure;
use super::masked_urls::masked_urls;

impl VcsFailure {
    /// The failure with `message` masked as in `args`: each URL's user part, from just after a `://` to the last `@`
    /// before the next `://` or the end, is shown as `***`; a password holding '://' is masked only after its last
    /// '://'. With `exit_status`; no args, no signal and no OS error: for callers and tests that make one.
    pub fn new(message: impl Into<String>, exit_status: Option<i32>) -> Self {
        VcsFailure { message: masked_urls(&message.into()), exit_status, args: Vec::new(), signal: None, os_error: None }
    }
}
