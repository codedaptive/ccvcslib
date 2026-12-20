use super::RunFolder;
use ccvcslib_data::VcsError;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_RUN: AtomicU64 = AtomicU64::new(0);

impl RunFolder {
    pub fn make() -> Result<RunFolder, VcsError> {
        loop {
            let n = NEXT_RUN.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("ccvcslib-run-{}-{n}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(RunFolder(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(VcsError::Failed(format!("cannot make a temporary folder: {error}").into())),
            }
        }
    }
}
