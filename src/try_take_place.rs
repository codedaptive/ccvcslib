//! `try_take_place`: one try, without waiting, to take a place in the in-process limit.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Adds one to `taken`, the places held now, and answers true, only when it is below `capacity`; otherwise leaves it
/// and answers false. A compare-and-swap loop, so threads racing for the last place never both take it.
#[allow(deprecated, reason = "fetch_update is deprecated for try_update, which rust-version 1.89 does not have")]
pub(crate) fn try_take_place(taken: &AtomicUsize, capacity: usize) -> bool {
    taken.fetch_update(Ordering::AcqRel, Ordering::Acquire, |held| (held < capacity).then_some(held + 1)).is_ok()
}
