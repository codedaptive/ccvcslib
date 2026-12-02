//! `RunFolder`: the fresh empty folder one git run, or one question's runs, works in, removed on every return.
//!
//! No sibling unit tests: it makes and removes a real folder, which a unit test may not; its ZITs are those of
//! `git_run_no_config`'s callers (`message_trailers` in `tests/vcs/git_vcs_tree_and_misc_reads.rs`,
//! `message_with_trailers` in `tests/vcs/git_vcs_object_writes.rs`).
//! Its methods stay in one impl block with the struct, against small-files rule 1, on purpose: Drop removes whatever
//! folder the private field names (`remove_dir_all`), so only `make` sets it and `path` only borrows it; splitting the
//! impl across files would make that field visible crate-wide.

use super::VcsError;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Numbers the run folders of one process, so two calls at once never share one.
static NEXT_RUN: AtomicU64 = AtomicU64::new(0);

/// The folder one run (or one question's runs) works in, under the system's temporary folder; dropping it removes
/// the folder, so every return path cleans up. `git_run_no_config` runs git in one; `TempIndex`
/// (src/temp_index.rs) keeps its index file in one.
pub(crate) struct RunFolder(PathBuf);

impl RunFolder {
    /// Makes `<temp>/ccvcslib-run-<pid>-<n>`, new and empty. A name already taken (left by an earlier process with
    /// the same pid) is skipped for the next `n`, never reused, since its contents could hold a repository; any other
    /// failure to make it is Failed.
    pub(crate) fn make() -> Result<RunFolder, VcsError> {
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

    /// The folder's path.
    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for RunFolder {
    fn drop(&mut self) {
        // A folder that cannot be removed leaves only an empty folder behind; the answer stands.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
