//! `Drop` for `InProcessPlace`: giving a place back to the in-process limit.

use super::in_process_place::InProcessPlace;
use std::sync::atomic::Ordering;

impl Drop for InProcessPlace {
    /// Takes one off the count of places held, so a thread waiting in `take_in_process_place` can take it.
    fn drop(&mut self) {
        self.taken.fetch_sub(1, Ordering::AcqRel);
    }
}
