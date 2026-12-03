//! `GIT_SLOT_VAR`: the variable that names, to a git and to everything it starts, the slot that git holds.

/// Set on every git the crate starts to the absolute path of the lock file it holds, or to `GIT_SLOT_IN_PROCESS` when
/// it holds an in-process place; read once from this process's own environment (`take_git_slot`). Its name does not
/// start with `GIT_`, so the Hook policy's removal of inherited `GIT_*` names keeps it.
pub(crate) const GIT_SLOT_VAR: &str = "CCVCSLIB_GIT_SLOT";
