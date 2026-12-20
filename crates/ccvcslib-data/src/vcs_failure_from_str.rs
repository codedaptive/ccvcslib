//! A `VcsFailure` from words alone.

use super::VcsFailure;

/// The failure with `message` (masked by `VcsFailure::new`) and no exit status: a failure that is not git exiting.
impl From<&str> for VcsFailure {
    fn from(message: &str) -> Self {
        VcsFailure::new(message, None)
    }
}
