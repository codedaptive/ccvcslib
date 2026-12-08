//! `PrivateIndex`: the path of the private index file `git_fill_through_own_index` fills through.
//!
//! No sibling unit tests: `beside` reads the real filesystem, which a unit test may not; its ZITs are those named in
//! src/git_fill_through_own_index.rs's header. Its `Drop` lives in src/private_index_drop.rs.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Tells apart the private indexes of one process's calls made in the same nanosecond.
static FILL_COUNTER: AtomicU64 = AtomicU64::new(0);

/// The private index file's path; dropping it removes the file and its `.lock` when present.
pub(crate) struct PrivateIndex(pub(crate) PathBuf);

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
