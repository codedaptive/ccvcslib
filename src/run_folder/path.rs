//! `RunFolder::path`: the folder's path, borrowed from the `RunFolder`.
//!
//! No sibling unit tests: it only borrows the path `make` set, and every `RunFolder` is made by `make`, which makes a
//! real folder, which a unit test may not; its ZITs are those of
//! `git_run_no_config`'s callers (`message_trailers` in `tests/vcs/git_vcs_tree_and_misc_reads.rs`,
//! `message_with_trailers` in `tests/vcs/git_vcs_object_writes.rs`), `git_commit_with_hooks`' (`commit_with_hooks_*`
//! in `tests/vcs/git_vcs_commit_writes.rs`) and `TempIndex::make`'s (listed in src/temp_index.rs).

use super::RunFolder;
use std::path::Path;

impl RunFolder {
    /// The folder's path.
    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}
