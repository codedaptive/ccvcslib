//! `git_abandon`: how the crate's runs (`git_run_child`, `git_run_counted`) stop a git `git_spawn` or `git_hook_run` started when
//! they cannot read its pipes, then give back its slot (a hook run's is none).
//!
//! No sibling unit tests: it kills and waits on a running git, which a unit test may not start; the path that calls it
//! is unreachable today (git_command pipes stdout and stderr), so no ZIT reaches it either.

use super::git_slot::GitSlot;
use std::process::Child;

/// Kills `child`, waits for it, then drops `slot`, so the slot is given back once git has exited or been killed, or
/// the wait failed (git may then still run). Both results are ignored: the run answers None either way.
pub(crate) fn git_abandon(mut child: Child, slot: GitSlot) {
    let _ = child.kill();
    let _ = child.wait();
    drop(slot);
}
