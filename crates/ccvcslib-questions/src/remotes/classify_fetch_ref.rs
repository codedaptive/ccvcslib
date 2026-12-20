//! `classify_fetch_ref`: `fetch_ref`'s git reply read as its outcome.

use ccvcslib_run_api::GitReply;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{FetchOutcome, VcsError};

/// Exit 0 is Fetched. Exit 128 whose stderr is exactly git's `fatal: couldn't find remote ref <remote_ref>` line is
/// MissingSource: the remote has no such ref, and git has written nothing. Any other reply is `reply_error`'s:
/// NotAWorkingCopy for a folder in no repository, Failed with git's trimmed stderr (masked by `VcsFailure::new`) and
/// exit code, Failed with the start message and OS error and no exit code when git could not be started, or
/// Unavailable.
pub(crate) fn classify_fetch_ref(reply: GitReply, remote_ref: &str) -> Result<FetchOutcome, VcsError> {
    let missing = format!("fatal: couldn't find remote ref {remote_ref}\n");
    match reply {
        GitReply::Ok(_) => Ok(FetchOutcome::Fetched),
        GitReply::Exit { status: Some(128), stderr, .. } if stderr == missing => Ok(FetchOutcome::MissingSource),
        other => Err(reply_error(other)),
    }
}
