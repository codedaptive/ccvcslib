//! `STOP_DEADLINES`: the deadlines the stop ZITs retry with, short to long, so a stop that lands before the hook has
//! written its child's pid retries instead of failing (the child is already started).

use std::time::Duration;

/// The deadlines a stop ZIT tries in turn, until one lets the hook write its child's pid before the stop.
#[doc(hidden)]
pub const STOP_DEADLINES: [Duration; 4] =
    [Duration::from_millis(300), Duration::from_secs(1), Duration::from_secs(3), Duration::from_secs(10)];
