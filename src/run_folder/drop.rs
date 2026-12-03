//! `Drop` for `RunFolder`: removing the folder and everything in it.
//!
//! No sibling unit tests: it removes a real folder, which a unit test may not; its ZITs are those of
//! `git_run_no_config`'s callers (`message_trailers` in `tests/vcs/git_vcs_tree_and_misc_reads.rs`,
//! `message_with_trailers` in `tests/vcs/git_vcs_object_writes.rs`), `git_commit_with_hooks`' (`commit_with_hooks_*`
//! in `tests/vcs/git_vcs_commit_writes.rs`) and `TempIndex::make`'s (listed in src/temp_index.rs).

use super::RunFolder;

impl Drop for RunFolder {
    fn drop(&mut self) {
        // A folder that cannot be removed leaves only an empty folder behind; the answer stands.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
