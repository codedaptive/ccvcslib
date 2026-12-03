//! `RunFolder::make`: a new, empty folder of this process's own under the system's temporary folder.
//!
//! No sibling unit tests: it makes a real folder, which a unit test may not; its ZITs are those of
//! `git_run_no_config`'s callers (`message_trailers` in `tests/vcs/git_vcs_tree_and_misc_reads.rs`,
//! `message_with_trailers` in `tests/vcs/git_vcs_object_writes.rs`), `git_commit_with_hooks`' (`commit_with_hooks_*`
//! in `tests/vcs/git_vcs_commit_writes.rs`) and `TempIndex::make`'s (listed in src/temp_index.rs).

use super::RunFolder;
use crate::VcsError;
use std::sync::atomic::{AtomicU64, Ordering};

/// Numbers the run folders of one process, so two calls at once never share one.
static NEXT_RUN: AtomicU64 = AtomicU64::new(0);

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
}
