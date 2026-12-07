//! `git_abandon`: how the crate's runs (`git_run_child`, `git_run_counted`) stop a git `git_spawn` or `git_hook_run`
//! started when they cannot read its pipes, then give back its slot.
//!
//! No sibling unit tests: it stops and waits on a running git, which a unit test may not start; the path that calls it
//! is unreachable today (git_command pipes stdout and stderr), so no ZIT reaches it either.

use super::git_slot::GitSlot;
use super::git_stop::git_stop;
use std::process::Child;

/// Stops `child`, its group when it has one, else it alone, and waits for it (`git_stop`), then drops `slot`, so the
/// slot is given back once git has exited or been killed.
pub(crate) fn git_abandon(mut child: Child, slot: GitSlot) {
    git_stop(&mut child, &slot.group);
    drop(slot);
}
