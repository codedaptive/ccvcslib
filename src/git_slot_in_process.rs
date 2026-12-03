//! `GIT_SLOT_IN_PROCESS`: the `GIT_SLOT_VAR` value of a git that holds an in-process place, not a lock file.

/// The token a git holding an in-process place gets; a process that inherits it holds one in-process place for each
/// git it starts and passes the same value on.
pub(crate) const GIT_SLOT_IN_PROCESS: &str = "in-process";
