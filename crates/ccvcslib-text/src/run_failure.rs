//! `run_failure`: an error read from a run's raw output, given the run's arguments and the signal that ended it.

use super::exit_signal::exit_signal;
use super::masked_args::masked_args;
use ccvcslib_data::VcsError;
use std::ffi::OsStr;
use std::process::ExitStatus;

/// A Failed `error` with `args` (as `masked_args` shows them) and `status`'s signal (`exit_signal`), its message and
/// exit status kept; any other error as it is. For the runs whose callers read git's raw output rather than a
/// `GitReply`, which carries both itself.
pub fn run_failure<S: AsRef<OsStr>>(error: VcsError, args: &[S], status: &ExitStatus) -> VcsError {
    match error {
        VcsError::Failed(mut failure) => {
            failure.args = masked_args(args);
            failure.signal = exit_signal(status);
            VcsError::Failed(failure)
        }
        other => other,
    }
}
