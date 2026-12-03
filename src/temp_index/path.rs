//! `TempIndex::path`: the index file's path, borrowed from the `TempIndex`.
//!
//! No sibling unit tests: it only borrows the path `make` stored, and a `TempIndex` comes only from `make`, which
//! makes a real folder, which a unit test may not; its one caller is `TempIndex::seeded`, whose ZITs are
//! `index_as_tree`'s in `tests/vcs/git_vcs_tree_writes.rs` and `changes`' in `tests/vcs/git_vcs_changes.rs`.

use super::TempIndex;
use std::path::Path;

impl TempIndex {
    /// The index file's path, inside the folder this `TempIndex` removes when dropped.
    pub(crate) fn path(&self) -> &Path {
        Path::new(&self.index)
    }
}
