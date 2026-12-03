//! `take_in_process_place`: a place in this process's in-process limit for one git, waiting for one to free.
//!
//! No sibling unit tests: it shares one process-wide count and sleeps while it waits, which a unit test may not; the
//! take itself is `try_take_place`'s, tested in `src/try_take_place_tests.rs`, and its ZITs are
//! `unusable_folder_limits_threads_to_n_gits` and `hook_inherits_in_process_limit_without_taking_slot_files` in
//! `tests/vcs/git_vcs_process_cap.rs`.

use super::git_group::GitGroup;
use super::git_slot::GitSlot;
use super::git_slot_held::GitSlotHeld;
use super::git_slot_in_process::GIT_SLOT_IN_PROCESS;
use super::git_slot_wait::git_slot_wait;
use super::in_process_place::InProcessPlace;
use super::slot_try::SlotTry;
use super::try_take_place::try_take_place;
use std::sync::atomic::AtomicUsize;

/// The places held now, by every thread of the process.
static TAKEN: AtomicUsize = AtomicUsize::new(0);

/// A place below `capacity` (`take_git_slot` gives N, or 1 in a process that inherited a slot token), taken by
/// `try_take_place` and waited for in `git_slot_wait` while every place is held; the slot it answers carries the token
/// `in-process`, and its git runs in a group of its own when `own` (`GitGroup`, as `take_git_slot` decides). None only
/// when the call is stopped (`CallScope::check`) during the wait.
pub(crate) fn take_in_process_place(capacity: usize, own: bool) -> Option<GitSlot> {
    let attempt = || {
        if try_take_place(&TAKEN, capacity) {
            SlotTry::Took(InProcessPlace { taken: &TAKEN })
        } else {
            SlotTry::Busy
        }
    };
    match git_slot_wait(attempt) {
        SlotTry::Took(place) => Some(GitSlot {
            held: GitSlotHeld::Place(place),
            token: GIT_SLOT_IN_PROCESS.into(),
            group: GitGroup::new(own),
        }),
        SlotTry::Busy | SlotTry::Unusable => None,
    }
}
