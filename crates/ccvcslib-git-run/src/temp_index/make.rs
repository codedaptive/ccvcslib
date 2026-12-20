//! `TempIndex::make`: a fresh `RunFolder` and the index path in it, no index file yet.
//!
//! No sibling unit tests: it makes a real folder (`RunFolder::make`), which a unit test may not; its ZITs are
//! `files_as_tree_*`, `tree_with_paths_*`, `tree_of_entries_*` and `index_as_tree_*` (through `seeded`) in
//! `tests/vcs/git_vcs_tree_writes.rs`, `commit_with_hooks_*` in `tests/vcs/git_vcs_commit_writes.rs` and `changes`'
//! (through `seeded`) in `tests/vcs/git_vcs_changes.rs`, which use it.

use super::TempIndex;
use crate::run_folder::RunFolder;
use ccvcslib_data::VcsError;

impl TempIndex {
    /// A fresh folder and the index path in it, no file yet (an empty index). Failed when the folder cannot be made
    /// (`RunFolder::make`) or its path is not UTF-8, since a run's env takes the path as text.
    pub fn make() -> Result<TempIndex, VcsError> {
        let folder = RunFolder::make()?;
        let path = folder.path().join("index");
        let Some(index) = path.to_str().map(str::to_owned) else {
            return Err(VcsError::Failed(format!("temporary index path is not UTF-8: {}", path.display()).into()));
        };
        Ok(TempIndex { _folder: folder, index })
    }
}
