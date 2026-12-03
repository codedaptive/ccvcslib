//! `git_slot_wait`: the crate's one wait for a slot file or an in-process place, ended when the call is stopped.
//!
//! Its unit tests are in `src/git_slot_wait_tests.rs`; its ZITs are `the_cap_holds_at_n_across_processes`,
//! `two_hook_questions_share_the_nested_slot_one_at_a_time` and `unusable_folder_limits_threads_to_n_gits` in
//! `tests/vcs/git_vcs_process_cap.rs`.

use super::call_scope::CallScope;
use super::slot_try::SlotTry;
use std::time::Duration;

/// How long the wait sleeps between tries. Short enough that a freed slot is taken within a small part of even a
/// quick git's run, and that the call's deadline and cancellation (spec section 11, checked at least every 50 ms) can
/// end the wait in time; long enough that a process waiting on a busy slot costs next to no CPU.
const INTERVAL: Duration = Duration::from_millis(20);

/// Makes `attempt` until it answers `Took` or `Unusable`, sleeping `INTERVAL` after each `Busy`, and answers that.
/// Every wait for a slot is a run of tries (`File::try_lock` for a file, never the blocking `lock`), so after each
/// `Busy` it asks `CallScope::check` whether the call armed on this thread is stopped (its deadline passed or its
/// handle cancelled); it answers `Busy` when it is, with the slot still held elsewhere.
pub(crate) fn git_slot_wait<T>(mut attempt: impl FnMut() -> SlotTry<T>) -> SlotTry<T> {
    loop {
        match attempt() {
            SlotTry::Busy if CallScope::check().is_some() => return SlotTry::Busy,
            SlotTry::Busy => std::thread::sleep(INTERVAL),
            answer => return answer,
        }
    }
}
