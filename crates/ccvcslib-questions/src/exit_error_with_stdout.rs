//! `exit_error_with_stdout`: a git exit read as the `VcsError` it means, its message carrying stdout as well as
//! stderr, for a command whose stdout may say why it failed.

use ccvcslib_run_api::GitReply;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{VcsError, VcsFailure};

/// `reply_error` of the exit with `stderr`; when that is Failed, its message becomes `stdout` trimmed and that message
/// joined by a line feed, an empty part left out, made through `VcsFailure::new` so stdout is masked too, its exit
/// status unchanged. It names no args and no signal: the caller, which holds the run, adds them (`run_failure`). Any
/// other answer (NotAWorkingCopy for exit 128 saying "not a git repository") is returned as is: `git commit` exits 1
/// when a hook refuses, never 128, so a hook's words cannot be read as that.
pub(crate) fn exit_error_with_stdout(status: Option<i32>, stdout: &[u8], stderr: &[u8]) -> VcsError {
    let stderr = String::from_utf8_lossy(stderr).into_owned();
    match reply_error(GitReply::Exit { status, stderr, args: Vec::new(), signal: None }) {
        VcsError::Failed(failure) => {
            let stdout = String::from_utf8_lossy(stdout);
            let parts = [stdout.trim(), failure.message.as_str()];
            let message = parts.iter().filter(|part| !part.is_empty()).copied().collect::<Vec<_>>().join("\n");
            VcsError::Failed({
                let mut value = VcsFailure::new(message, failure.exit_status);
                value.args = failure.args;
                value.signal = failure.signal;
                value
            })
        }
        other => other,
    }
}
