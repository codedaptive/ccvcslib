//! `VcsError`: why a version-control question got no answer.

use super::{Stop, VcsFailure};
use std::path::PathBuf;

/// Why a `Vcs` method, or one of `GitVcs`'s own methods, gave no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VcsError {
    /// The folder is not inside a working copy, or does not exist or is not a folder.
    NotAWorkingCopy,
    /// There is no version-control system to run, or the crate's own time limit (stuck, or past its cap) stopped it.
    Unavailable,
    /// It ran and failed, could not be started, or gave an answer that cannot be used: the failure carries the message
    /// that says why; when git exited non-zero with a code, that code; the arguments git ran with; when a signal the
    /// crate did not send ended git, that signal; and when git could not be started, the OS error number.
    Failed(VcsFailure),
    /// The call passed its deadline or its handle was cancelled, so it stopped before it answered; a git it had
    /// started was stopped first. What git wrote before the stop stays; the caller reads the state again before going
    /// on.
    Stopped {
        /// What stopped the call.
        stop: Stop,
        /// Lock files in the caller's repository that a stopped write run left: absent before the run started and present
        /// after it was stopped, as absolute paths. Nothing is removed, since another git may hold it now.
        locks_left: Vec<PathBuf>,
    },
}
