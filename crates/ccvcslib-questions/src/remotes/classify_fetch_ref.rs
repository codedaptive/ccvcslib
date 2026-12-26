//! `classify_fetch_ref`: `fetch_ref`'s git reply read as its outcome.

use ccvcslib_run_api::GitReply;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{FetchOutcome, VcsError};

pub(crate) fn classify_fetch_ref(reply: GitReply, remote_ref: &str) -> Result<FetchOutcome, VcsError> {
    let missing = format!("fatal: couldn't find remote ref {remote_ref}");
    match reply {
        GitReply::Ok(_) => Ok(FetchOutcome::Fetched),
        GitReply::Exit { status: Some(128), stderr, .. } if stderr.split('\n').any(|line| line == missing) => {
            Ok(FetchOutcome::MissingSource)
        }
        other => Err(reply_error(other)),
    }
}
