//! `CallScope::locks_left`: the lock paths noted on the call this scope armed.
//!
//! No sibling unit tests: `CallScope`'s methods are tested together in `src/call_scope_tests.rs`.

use super::{CallScope, ARMED};
use std::path::PathBuf;

impl CallScope {
    /// The lock paths noted on the call this scope armed, in the order they were first noted.
    pub(crate) fn locks_left(&self) -> Vec<PathBuf> {
        ARMED.with(|cell| cell.borrow().as_ref().map(|armed| armed.locks_left.clone()).unwrap_or_default())
    }
}
