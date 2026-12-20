//! `release_tags_reply`: an `ls-remote --tags origin` reply read as its listing.

use ccvcslib_run_api::GitReply;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{VcsError, VcsFailure};

/// A success is stdout as lossy UTF-8, trimmed. An exit is Failed with the message "<status or `signal`>: <first
/// stderr line>" (git's exit code, or the word `signal` when a signal ended git, then the first line git wrote to
/// stderr), masked by `VcsFailure::new`, and git's exit status, args and signal carried; it is not read by
/// `reply_error`, since a remote query outside a working copy is still a failed remote query. A Failed reply (git's
/// exit unknown), NotAWorkingCopy (no folder to run in) and Unavailable are `reply_error`'s.
pub fn release_tags_reply(reply: GitReply) -> Result<String, VcsError> {
    match reply {
        GitReply::Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).trim().to_string()),
        GitReply::Exit { status, stderr, args, signal } => {
            let message = format!(
                "{}: {}",
                status.map_or_else(|| "signal".to_string(), |status| status.to_string()),
                stderr.lines().next().unwrap_or("")
            );
            Err(VcsError::Failed({
                let mut value = VcsFailure::new(message, status);
                value.args = args;
                value.signal = signal;
                value
            }))
        }
        other @ (GitReply::Failed(_) | GitReply::NotAWorkingCopy | GitReply::Unavailable) => Err(reply_error(other)),
    }
}
