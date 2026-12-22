//! `git_read_failure`: the Failed a run answers when one of git's pipes cannot be read to its end, or its reader
//! thread panicked.

use ccvcslib_text::exit_signal;
use ccvcslib_text::masked_args;
use ccvcslib_data::{VcsError, VcsFailure};
use std::ffi::OsStr;
use std::io;
use std::process::ExitStatus;

/// Failed for a git run with `args` that ended with `status` when its `stream` ("stdout" or "stderr") could not be
/// read: `git's <stream> could not be read: <error>` when the read failed with `error`, `the reader of git's <stream>
/// panicked` when there is none. Git started, so there is no OS error; the exit status is git's exit code when it is
/// not 0, the signal `exit_signal`'s, the args as `masked_args` shows them.
pub(crate) fn git_read_failure<S: AsRef<OsStr>>(
    stream: &str,
    error: Option<&io::Error>,
    status: &ExitStatus,
    args: &[S],
) -> VcsError {
    let message = match error {
        Some(error) => format!("git's {stream} could not be read: {error}"),
        None => format!("the reader of git's {stream} panicked"),
    };
    VcsError::Failed({
        let mut value = VcsFailure::new(message, status.code().filter(|&code| code != 0));
        value.args = masked_args(args);
        value.signal = exit_signal(status);
        value
    })
}
