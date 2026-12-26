//! `classify_fetch_ref`: `fetch_ref`'s git reply read as its outcome.

use super::git_reply::GitReply;
use super::reply_error::reply_error;
use super::{FetchOutcome, VcsError};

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
