//! `InProcessPlace`: one place held in the process's in-process limit, given back when dropped
//! (`in_process_place_drop`).

use std::sync::atomic::AtomicUsize;

/// A place counted in `taken`, the process-wide count of places held (`take_in_process_place`'s); dropping it takes
/// one off that count.
pub(crate) struct InProcessPlace {
    pub(crate) taken: &'static AtomicUsize,
}
