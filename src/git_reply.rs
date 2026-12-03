//! What one git call gave back (`GitReply`), before any caller reads it.

use super::VcsFailure;

/// The outcome of `git_run_with_input` (and `git_run` over it): git's raw stdout on exit 0, its exit and stderr
/// otherwise, a failure when git ran but its exit is unknown, or no answer at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GitReply {
    /// Exit 0: stdout as git wrote it, untrimmed.
    Ok(Vec<u8>),
    /// A non-zero exit (`status` is None when a signal ended it), with stderr read as lossy UTF-8.
    Exit { status: Option<i32>, stderr: String },
    /// Git ran but the system did not report its exit, so git was stopped (`stop_failed_wait`); the failure carries no
    /// exit status.
    Failed(VcsFailure),
    /// Git could not be started, its output could not be read, the call was stopped (`CallScope`), or (bounded calls
    /// only) `wait_bounded` gave up on it.
    Unavailable,
}
