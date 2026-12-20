//! `SHORTENED_GIT_BOUNDS`: the test-only shortening of the stall and cap (crate-private, `cfg(test)`), read by
//!
//! No sibling unit tests: it is a test seam with no behaviour of its own; the ZITs that set it are its tests.

use std::cell::Cell;
use std::time::Duration;

thread_local! {
    /// `(stall, cap)` replacing `GIT_STALL` and `GIT_CAP` for git calls on this thread, or None for the real bounds.
    #[doc(hidden)]
    pub static SHORTENED_GIT_BOUNDS: Cell<Option<(Duration, Duration)>> = const { Cell::new(None) };
}
