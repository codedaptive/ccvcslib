//! A `VcsFailure` from an owned message alone.

use super::VcsFailure;

/// The failure with `message` (masked by `VcsFailure::new`) and no exit status: a failure that is not git exiting.
impl From<String> for VcsFailure {
    fn from(message: String) -> Self {
        VcsFailure::new(message, None)
    }
}
