//! `CallScope::enter`: arming this thread with one call's control.
//!
//! No sibling unit tests: `CallScope`'s methods are tested together in `src/call_scope_tests.rs`.

use super::{Armed, CallScope, ARMED};
use crate::CallControl;
use std::marker::PhantomData;
use std::time::Instant;

impl CallScope {
    /// Arms this thread with `control`, its deadline counted from now, and no stop yet.
    pub(crate) fn enter(control: &CallControl) -> CallScope {
        let armed = Armed {
            deadline_at: control.deadline.and_then(|after| Instant::now().checked_add(after)),
            cancel: control.cancel.clone(),
            stop: None,
            locks_left: Vec::new(),
            failed_wait: false,
        };
        CallScope { previous: ARMED.with(|cell| cell.replace(Some(armed))), _not_send: PhantomData }
    }
}
