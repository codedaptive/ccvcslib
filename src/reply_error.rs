//! `reply_error`: a git reply read as the `VcsError` it means.

use super::git_reply::GitReply;
use super::stderr_means_no_working_copy::stderr_means_no_working_copy;
use super::{VcsError, VcsFailure};

pub(crate) fn reply_error(reply: GitReply) -> VcsError {
    match reply {
        GitReply::Exit { status: Some(128), stderr, .. } if stderr_means_no_working_copy(&stderr) => {
            VcsError::NotAWorkingCopy
        }
        GitReply::Exit { status, stderr, args, signal } => {
            VcsError::Failed(VcsFailure { args, signal, ..VcsFailure::new(stderr.trim(), status) })
        }
        GitReply::Failed(failure) => VcsError::Failed(failure),
        GitReply::NotAWorkingCopy => VcsError::NotAWorkingCopy,
        GitReply::Unavailable => VcsError::Unavailable,
        GitReply::Ok(_) => VcsError::Failed("empty answer".into()),
    }
}
