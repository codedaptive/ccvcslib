//! `Drop` for `PrivateIndex`: removing the private index file and its lock.
//!
//! No sibling unit tests: it removes real files, which a unit test may not; its ZITs are
//! `sparse_off_fills_a_copy_without_an_index` and its `_from_a_relative_dir` sibling in
//! tests/vcs/git_vcs_sparse_off.rs, and `sparse_off_repeat_after_stopped_fill_writes_every_file` in
//! tests/vcs/git_vcs_under_locks.rs.

use super::private_index::PrivateIndex;
use super::with_lock_suffix::with_lock_suffix;
use std::fs;

impl Drop for PrivateIndex {
    /// Removes the file and its `.lock`; either may be absent (never written, or already installed), and there is
    /// nothing to do then.
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        let _ = fs::remove_file(with_lock_suffix(&self.0));
    }
}
