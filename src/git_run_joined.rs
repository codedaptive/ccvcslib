//! `git_run_joined`: how the crate's runs (`git_run_child`, `git_run_counted`) join their pipe threads after git
//! exits, holding the slot as long as the call needs it.
//!
//! No sibling unit tests: it acts on a real git and its threads, which a unit test may not start; its ZITs are
//! `take_git_slot_integration`'s in `src/take_git_slot_tests.rs` and `git_stop_integration`'s in
//! `src/git_stop_tests.rs`.

use super::call_scope::CallScope;
use super::git_slot::GitSlot;
use super::git_stop::git_stop;
use super::VcsError;
use std::process::Child;

/// What `join` answers for `child`, a git that has exited holding `slot`, or Unavailable when `join` answers None. A
/// call with no deadline or handle armed (`CallScope::armed`) drops `slot` before `join`, since a process git started
/// may hold a pipe for as long as it lives; an armed call keeps it until `join` ends or its stop finishes. When `join`
/// answers None and the armed call is stopped (`CallScope::check`; a process git started still holds a pipe), the
/// git's group is stopped when it has one, else git alone (`git_stop`), before the slot is given back.
pub(crate) fn git_run_joined<T>(
    child: &mut Child,
    slot: GitSlot,
    join: impl FnOnce() -> Option<T>,
) -> Result<T, VcsError> {
    let slot = CallScope::armed().then_some(slot);
    let joined = join();
    if let (None, Some(slot)) = (&joined, &slot) {
        if CallScope::check().is_some() {
            git_stop(child, &slot.group);
        }
    }
    joined.ok_or(VcsError::Unavailable)
}
