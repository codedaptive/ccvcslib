//! `try_slot_file`: one try, without waiting, to hold the slot file at a path.
//!
//! No sibling unit tests: it locks real files, which a unit test may not; its ZITs are
//! `the_cap_holds_at_n_across_processes`, `two_hook_questions_share_the_nested_slot_one_at_a_time` and
//! `an_unusable_slot_file_runs_the_call_in_the_in_process_limit` in `tests/vcs/git_vcs_process_cap.rs`.

use super::open_slot_file::open_slot_file;
use super::slot_try::SlotTry;
use std::fs::{File, TryLockError};
use std::path::Path;

/// `Took` with the file at `path`, open (`open_slot_file`) and exclusively locked (`File::try_lock`, never the
/// blocking `lock`); `Busy` when another open handle holds its lock; `Unusable` when it cannot be opened, is not the
/// user's own, or locking it fails for any other reason.
pub(crate) fn try_slot_file(path: &Path) -> SlotTry<File> {
    let Some(file) = open_slot_file(path) else {
        return SlotTry::Unusable;
    };
    match file.try_lock() {
        Ok(()) => SlotTry::Took(file),
        Err(TryLockError::WouldBlock) => SlotTry::Busy,
        Err(TryLockError::Error(_)) => SlotTry::Unusable,
    }
}
