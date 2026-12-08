//! `Drop` for `PrivateIndex`: removing the private index file and its lock.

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
