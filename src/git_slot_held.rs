//! `GitSlotHeld`: what one git holds under the cap on git processes.

use super::in_process_place::InProcessPlace;
use std::fs::File;

/// A slot file (one of the N, or a nested one), open and exclusively locked, or a place in the in-process limit.
/// Each is held only to be dropped: closing the file drops its lock, and dropping the place gives it back.
#[expect(dead_code, reason = "each is held only for what dropping it frees; neither is read")]
pub(crate) enum GitSlotHeld {
    File(File),
    Place(InProcessPlace),
}
