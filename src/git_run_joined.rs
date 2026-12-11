//! `git_run_joined`: how the crate's runs (`git_run_child`, `git_run_counted`) join their pipe threads after git
//! exits, holding the slot as long as the call needs it.
//!
//! No sibling unit tests: it acts on a real git and its threads, which a unit test may not start; its ZITs are
//! `take_git_slot_integration`'s in `src/take_git_slot_tests.rs`, `git_stop_integration`'s in
//! `src/git_stop_tests.rs` and `git_run_signing_integration`'s in `src/git_run_signing_tests.rs`.

use super::call_scope::CallScope;
use super::git_slot::GitSlot;
use super::git_stop::git_stop;
use super::VcsError;
use std::process::Child;

/// What `join` answers for `child`, a git that has exited holding `slot`, its error unchanged. A call with no
/// deadline or handle armed (`CallScope::armed`) frees the slot's lock or in-process place before `join` (section 6,
/// item 1), since a process git started may hold a pipe for as long as it lives; the signing run
/// (`GitGroup::session`) frees it too when unarmed, and keeps only its group, so its stop still reaches the signer. An
/// armed call keeps the slot until `join` ends or the stop finishes. When `join` answers an error and the armed call
/// is stopped (`CallScope::check`), or git is the signing run (its `join` gave up: at the limit, section 27 step 6; or
/// when a reader failed), a process git started may still hold a pipe, so the git's group is stopped when it has one,
/// else git alone (`git_stop`), before an armed call's slot is given back.
pub(crate) fn git_run_joined<T>(
    child: &mut Child,
    slot: GitSlot,
    join: impl FnOnce() -> Result<T, VcsError>,
) -> Result<T, VcsError> {
    let armed = CallScope::armed();
    let GitSlot { held, group, .. } = slot;
    let held = armed.then_some(held);
    let joined = join();
    if joined.is_err() && ((armed && CallScope::check().is_some()) || group.session) {
        git_stop(child, &group);
    }
    drop(held);
    joined
}
