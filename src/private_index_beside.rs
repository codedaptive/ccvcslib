//! `PrivateIndex::beside`: a path in the index's folder that does not exist yet, for one fill's private index.
//!
//! No sibling unit tests: it reads the real filesystem, which a unit test may not; its ZITs are
//! `sparse_off_fills_a_copy_without_an_index` and its `_from_a_relative_dir` sibling in
//! tests/vcs/git_vcs_sparse_off.rs, and `sparse_off_repeat_after_stopped_fill_writes_every_file` in
//! tests/vcs/git_vcs_under_locks.rs.

use super::private_index::PrivateIndex;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Tells apart the private indexes of one process's calls made in the same nanosecond.
static FILL_COUNTER: AtomicU64 = AtomicU64::new(0);

impl PrivateIndex {
    /// A path in `index`'s folder that does not exist yet, unique to this call.
    pub(crate) fn beside(index: &Path) -> PrivateIndex {
        let folder = index.parent().unwrap_or(Path::new("."));
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
        loop {
            let count = FILL_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = folder.join(format!("ccvcslib-fill-{}-{nanos}-{count}.index", std::process::id()));
            if path.symlink_metadata().is_err() {
                return PrivateIndex(path);
            }
        }
    }
}
