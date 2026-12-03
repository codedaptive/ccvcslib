//! `Drop` for `CallScope`: restoring the call armed before.
//!
//! No sibling unit tests: `CallScope`'s methods are tested together in `src/call_scope_tests.rs`.

use super::{CallScope, ARMED};

impl Drop for CallScope {
    fn drop(&mut self) {
        let previous = self.previous.take();
        ARMED.with(|cell| *cell.borrow_mut() = previous);
    }
}
