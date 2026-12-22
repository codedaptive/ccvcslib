//! What one git call gave back (`GitReply`), before any caller reads it.

use ccvcslib_data::VcsFailure;

/// The outcome of `git_run_with_input` (and `git_run` over it): git's raw stdout on exit 0, its exit, stderr, args and
/// signal otherwise; Failed when git could not be started, its output could not be read, or it ran but its exit is
/// unknown; NotAWorkingCopy when there is no folder to start git in; Unavailable when there is no answer at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitReply {
    /// Exit 0: stdout as git wrote it, untrimmed.
    Ok(Vec<u8>),
    /// A non-zero exit (`status` is None when a signal ended it), with stderr read as lossy UTF-8, the run's `args` as
    /// `masked_args` shows them, and the `signal` that ended git (None when it exited with a code). Any signal here is
    /// one the crate did not send: its own stops answer before an exit is read.
    Exit { status: Option<i32>, stderr: String, args: Vec<String>, signal: Option<i32> },
    /// Git could not be started (`start_retry`; the failure carries the OS error); git's stdout or stderr could not
    /// be read, or its reader thread failed or panicked (the exit status only when non-zero, the signal if one); or
    /// git ran but the system did not report its exit, so git was stopped (`stop_failed_wait`; no exit status). Each
    /// carries the run's args.
    Failed(VcsFailure),
    /// The folder git would start in does not exist or is not a folder (`not_a_folder`); no git was started.
    NotAWorkingCopy,
    /// No git was found, the call was stopped (`CallScope`), (bounded calls only) `wait_bounded` gave up on it, or the
    /// signing run's feeder or readers were still running at its total limit after git exited (`git_run_child`,
    /// `git_joined_read`).
    Unavailable,
}
