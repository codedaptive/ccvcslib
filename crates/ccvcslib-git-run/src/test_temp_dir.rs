//! `TempDir`: a fresh folder for one test, removed when dropped. For unit and integration tests alike.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A fresh, empty folder under the system temp folder, named after the test, the process and a counter. The path is
/// canonical, because git reports resolved paths: macOS `/var` is a link to `/private/var`, and a Windows 8.3 short
/// name such as `RUNNER~1` is printed long. On Windows the verbatim `\\?\` that canonicalizing puts before a drive path
/// is then dropped, because git cannot take a verbatim path; any other verbatim form is kept as it is. The folder is
/// removed with everything in it when dropped.
#[doc(hidden)]
pub struct TempDir {
    /// The folder.
    pub path: PathBuf,
}

impl TempDir {
    /// Create the folder; `tag` names the test.
    pub fn new(tag: &str) -> TempDir {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let raw = std::env::temp_dir().join(format!("ccvcslib-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raw);
        std::fs::create_dir_all(&raw).expect("create temp dir");
        let path = std::fs::canonicalize(&raw).expect("canonical temp dir");
        #[cfg(windows)]
        let path = without_verbatim_drive(path);
        TempDir { path }
    }

    /// A path inside the folder.
    pub fn join(&self, rel: &str) -> PathBuf {
        self.path.join(rel)
    }
}

/// `path` without a leading `\\?\` when what follows is a plain drive path (`X:\...`); otherwise (a `\\?\UNC\...` or
/// other verbatim form, or a path that is not UTF-8) `path` unchanged.
#[cfg(windows)]
fn without_verbatim_drive(path: PathBuf) -> PathBuf {
    path.to_str()
        .and_then(|text| text.strip_prefix(r"\\?\"))
        .filter(|rest| matches!(rest.as_bytes(), [drive, b':', b'\\', ..] if drive.is_ascii_alphabetic()))
        .map(PathBuf::from)
        .unwrap_or(path)
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
