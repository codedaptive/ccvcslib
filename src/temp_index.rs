//! `TempIndex`: an index file of its own for one question's git runs, in a fresh `RunFolder`, removed on every
//! return.
//!
//! No sibling unit tests: it makes and removes a real folder, which a unit test may not; its ZITs are
//! `files_as_tree_*`, `tree_with_paths_*`, `tree_of_entries_*` and `index_as_tree_*` (through `seeded`) in
//! `tests/vcs/git_vcs_tree_writes.rs`, `commit_with_hooks_*` in `tests/vcs/git_vcs_commit_writes.rs` and `changes`'
//! (through `seeded`) in `tests/vcs/git_vcs_changes.rs`, which use `make`.
//! `make`, `path` and `env` each sit in their own child module in `temp_index/`, so they reach the private fields
//! without widening them (`seeded`, in src/temp_index_seeded.rs, reads no field, only `make` and `path`).

use super::run_folder::RunFolder;

mod env;
mod make;
mod path;

/// The index file `<folder>/index` inside a fresh `RunFolder`, which `make` does not create: git reads an absent index
/// file as an empty index and writes the file (and its `index.lock`) on the first run that changes it. A run uses it by
/// putting `env()` in its env list; `git_command` applies a run's env last, after the policy's removals and
/// the call's sets, so `GIT_INDEX_FILE` is this file whatever the caller's environment holds, and the working copy's
/// real index file is never written (`TempIndex::seeded` only reads it, to copy it). `env()` also sets
/// `core.splitIndex=false`, so git writes this index whole and nothing lands in the git dir (no `sharedindex.*`
/// base), even in a repository with `core.splitIndex=true` (git 2.31 or later, which reads `GIT_CONFIG_COUNT`).
/// Dropping it removes the folder and everything git wrote in it, so every return path cleans up. `TempIndex::seeded`
/// starts it as a copy of the working copy's index.
pub(crate) struct TempIndex {
    /// Held only so that dropping the `TempIndex` drops it, removing the folder.
    _folder: RunFolder,
    index: String,
}
