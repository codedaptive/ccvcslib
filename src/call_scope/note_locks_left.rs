//! `CallScope::note_locks_left`: noting the lock paths a stopped run left on the armed call.
//!
//! No sibling unit tests: `CallScope`'s methods are tested together in `src/call_scope_tests.rs`.

use super::{CallScope, ARMED};
use std::path::PathBuf;

impl CallScope {
    /// Adds `paths` to the lock paths the call armed on this thread names, each once; nothing when nothing is armed.
    pub(crate) fn note_locks_left(paths: impl IntoIterator<Item = PathBuf>) {
        ARMED.with(|cell| {
            let mut slot = cell.borrow_mut();
            let Some(armed) = slot.as_mut() else { return };
            for path in paths {
                if !armed.locks_left.contains(&path) {
                    armed.locks_left.push(path);
                }
            }
        });
    }
}
