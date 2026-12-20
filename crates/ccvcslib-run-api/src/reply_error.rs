//! `reply_error`: a git reply read as the `VcsError` it means.

use super::git_reply::GitReply;
use ccvcslib_data::{VcsError, VcsFailure};

/// Exit 128 whose stderr says "not a git repository" (any case; `git_run` sets `LC_ALL=C`, so it is English) is
/// NotAWorkingCopy; any other exit, a signal's included, is Failed with stderr trimmed (masked by `VcsFailure::new`)
/// and git's exit status, args and signal carried; a Failed reply (git not started, its output could not be read, or
/// its exit unknown) is Failed with its failure as it is; NotAWorkingCopy (no folder at `cwd`) and Unavailable stay as
/// they are. A success is Failed("empty answer") with no status: callers pass one here when its output held no answer.
pub fn reply_error(reply: GitReply) -> VcsError {
    match reply {
        GitReply::Exit { status: Some(128), stderr, .. } if stderr.to_lowercase().contains("not a git repository") => {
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
