use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_NAME: AtomicU64 = AtomicU64::new(0);

pub(super) fn fresh_name(dir: &Path, stem: &str) -> PathBuf {
    let pid = std::process::id();
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    loop {
        let count = NEXT_NAME.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("{stem}-{pid}-{nanos}-{count}"));
        if path.symlink_metadata().is_err() {
            return path;
        }
    }
}
