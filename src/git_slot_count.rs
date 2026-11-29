//! `git_slot_count`: how many git processes the cap lets run at once.

use std::num::NonZeroUsize;

/// The most slots there are, so the most gits the crate starts that run at once for one user: the CPU count, at most
/// 8. `cpus` is None when the CPU count cannot be read, and then the count is 8.
pub(crate) fn git_slot_count(cpus: Option<NonZeroUsize>) -> usize {
    cpus.map_or(8, |cpus| cpus.get().min(8))
}
