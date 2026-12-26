//! `reply_error`: a git reply read as the `VcsError` it means.

use super::git_reply::GitReply;
use super::stderr_means_no_working_copy::stderr_means_no_working_copy;
use ccvcslib_data::{VcsError, VcsFailure};

pub fn reply_error(reply: GitReply) -> VcsError {
    match reply {
        GitReply::Exit { status: Some(128), stderr, .. } if stderr_means_no_working_copy(&stderr) => {
            VcsError::NotAWorkingCopy
        }
        GitReply::Exit { status, stderr, args, signal } => {
            VcsError::Failed({
                let mut value = VcsFailure::new(stderr.trim(), status);
                value.args = args;
                value.signal = signal;
                value
            })
        }
        GitReply::Failed(failure) => VcsError::Failed(failure),
        GitReply::NotAWorkingCopy => VcsError::NotAWorkingCopy,
        GitReply::Unavailable => VcsError::Unavailable,
        GitReply::Ok(_) => VcsError::Failed("empty answer".into()),
    }
}
