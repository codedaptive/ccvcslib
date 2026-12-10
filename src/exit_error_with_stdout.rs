//! `exit_error_with_stdout`: a git exit read as the `VcsError` it means, its message carrying stdout as well as
//! stderr, for a command whose stdout may say why it failed.

use super::git_reply::GitReply;
use super::reply_error::reply_error;
use super::{VcsError, VcsFailure};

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
            VcsError::Failed(VcsFailure {
                args: failure.args,
                signal: failure.signal,
                ..VcsFailure::new(message, failure.exit_status)
            })
        }
        other => other,
    }
}
