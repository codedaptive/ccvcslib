//! `GitSlotToken`: what this process's inherited `GIT_SLOT_VAR` tells it to hold for each git it starts.

use std::path::PathBuf;

/// `Fresh` when no token was inherited: a slot file of the N. `Nested` with the nested lock file to hold, one level
/// below the slot the parent git holds. `InProcess` when the process holds an in-process place for each git.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum GitSlotToken {
    Fresh,
    Nested(PathBuf),
    InProcess,
}
