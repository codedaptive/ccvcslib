//! `Drop` for `CallScope`: restoring the call armed before.
//!

use super::{CallScope, ARMED};

impl Drop for CallScope {
    fn drop(&mut self) {
        let previous = self.previous.take();
        ARMED.with(|cell| *cell.borrow_mut() = previous);
    }
}
