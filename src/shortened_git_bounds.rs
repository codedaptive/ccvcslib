//! `SHORTENED_GIT_BOUNDS`: the test-only shortening of the stall and cap (crate-private, `cfg(test)`), read by
//! `git_limit_bounds` and set by the ZITs of `wait_bounded_integration::writer_limits` in `src/wait_bounded_tests.rs`,
//! of `ref_writes_unlimited_integration` in `src/ref_writes_unlimited_tests.rs` and of `git_run_signing_integration` in
//! `src/git_run_signing_tests.rs`.
//!
//! No sibling unit tests: it is a test seam with no behaviour of its own; the ZITs that set it are its tests.

use std::cell::Cell;
use std::time::Duration;

thread_local! {
    /// `(stall, cap)` replacing `GIT_STALL` and `GIT_CAP` for git calls on this thread, or None for the real bounds.
    pub(crate) static SHORTENED_GIT_BOUNDS: Cell<Option<(Duration, Duration)>> = const { Cell::new(None) };
}
