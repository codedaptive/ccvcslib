//! `git_abandon`: how the crate's runs (`git_run_child`, `git_run_counted`) stop a git `git_spawn`, `git_hook_run` or
//! `git_run_signing` started when its stdout and stderr pipes were not made, give back its slot and answer why.
//!
//! No sibling unit tests: it stops and waits on a running git, which a unit test may not start; the path that calls it
//! is unreachable today (git_command pipes stdout and stderr), so no ZIT reaches it either.

use super::git_slot::GitSlot;
use super::git_stop::git_stop;
use ccvcslib_text::masked_args;
use ccvcslib_data::{VcsError, VcsFailure};
use std::ffi::OsStr;
use std::process::Child;

/// Stops `child`, the git run with `args`, its group when it has one, else it alone, and waits for it (`git_stop`),
/// then drops `slot`, so the slot is given back once git has exited or been killed. Answers Failed with the message
/// `git's stdout and stderr pipes were not made` and `args` as `masked_args` shows them, with no exit status, signal
/// or OS error.
pub(crate) fn git_abandon<S: AsRef<OsStr>>(mut child: Child, slot: GitSlot, args: &[S]) -> VcsError {
    git_stop(&mut child, &slot.group);
    drop(slot);
    VcsError::Failed({
        let mut value = VcsFailure::new("git's stdout and stderr pipes were not made", None);
        value.args = masked_args(args);
        value
    })
}
