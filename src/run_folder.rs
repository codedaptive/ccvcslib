//! `RunFolder`: the fresh empty folder one git run, or one question's runs, works in, removed on every return.
//!
//! No sibling unit tests: it makes and removes a real folder, which a unit test may not; its ZITs are those of
//! `git_run_no_config`'s callers (`message_trailers` in `tests/vcs/git_vcs_tree_and_misc_reads.rs`,
//! `message_with_trailers` in `tests/vcs/git_vcs_object_writes.rs`), `git_commit_with_hooks`' (`commit_with_hooks_*`
//! in `tests/vcs/git_vcs_commit_writes.rs`) and `TempIndex::make`'s (listed in src/temp_index.rs).
//! `make`, `path` and `Drop` each sit in their own child module in `run_folder/`, so they reach the private field
//! without widening it: Drop removes whatever folder that field names (`remove_dir_all`), so only `make` sets it and
//! `path` only borrows it.

use std::path::PathBuf;

mod drop;
mod make;
mod path;

/// The folder one run (or one question's runs) works in, under the system's temporary folder; dropping it removes
/// the folder, so every return path cleans up. `git_run_no_config` runs git in one; `TempIndex`
/// (src/temp_index.rs) keeps its index file in one.
pub(crate) struct RunFolder(PathBuf);
