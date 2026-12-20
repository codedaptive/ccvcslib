//! `TempIndex::env`: the env pairs that point a git run at this index and keep it whole: `index_env_pairs` called with
//! the path `make` stored.
//!
//! No sibling unit tests: it only forwards the stored path to `index_env_pairs`, whose pairs are unit-tested in
//! `index_as_tree_*` in `tests/vcs/git_vcs_tree_writes.rs`, `commit_with_hooks_*` in
//! `tests/vcs/git_vcs_commit_writes.rs` and `changes`' in `tests/vcs/git_vcs_changes.rs`.

use super::TempIndex;
use ccvcslib_text::index_env_pairs;

impl TempIndex {
    /// The pairs a run puts in its env list to read and write this index: `index_env_pairs` for its path.
    pub fn env(&self) -> [(&'static str, Option<&str>); 4] {
        index_env_pairs(&self.index)
    }
}
