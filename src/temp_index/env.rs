//! `TempIndex::env`: the env pairs that point a git run at this index and keep it whole.
//!
//! No sibling unit tests: it only builds pairs from the path `make` stored, and a `TempIndex` comes only from `make`,
//! which makes a real folder, which a unit test may not; its ZITs are `files_as_tree_*`, `tree_with_paths_*`,
//! `tree_of_entries_*` and `index_as_tree_*` in `tests/vcs/git_vcs_tree_writes.rs`, `commit_with_hooks_*` in
//! `tests/vcs/git_vcs_commit_writes.rs` and `changes`' in `tests/vcs/git_vcs_changes.rs`.

use super::TempIndex;

impl TempIndex {
    /// The pairs a run puts in its env list to read and write this index: `GIT_INDEX_FILE` set to its path, and
    /// `core.splitIndex=false` given as environment config (`GIT_CONFIG_COUNT`/`KEY_0`/`VALUE_0`), which makes git
    /// write the index whole, dropping any split copied from the real index, so no shared base is written into the
    /// git dir. The policy removes inherited `GIT_CONFIG_COUNT`/`KEY_<n>`/`VALUE_<n>`, so these do not collide.
    pub(crate) fn env(&self) -> [(&'static str, Option<&str>); 4] {
        [
            ("GIT_INDEX_FILE", Some(&self.index)),
            ("GIT_CONFIG_COUNT", Some("1")),
            ("GIT_CONFIG_KEY_0", Some("core.splitIndex")),
            ("GIT_CONFIG_VALUE_0", Some("false")),
        ]
    }
}
