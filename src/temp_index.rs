//! `TempIndex`: an index file of its own for one question's git runs, in a fresh `RunFolder`, removed on every
//! return.
//!
//! No sibling unit tests: it makes and removes a real folder, which a unit test may not; its ZITs are
//! `files_as_tree_*`, `tree_with_paths_*` and `tree_of_entries_*` in `tests/vcs/git_vcs_tree_writes.rs` and
//! `commit_with_hooks_*` in `tests/vcs/git_vcs_commit_writes.rs`, which use `make`.
//! `make`, `path` and `env` stay in one impl block with the struct, against small-files rule 1, on purpose: the index
//! path must stay inside its own `RunFolder`, and splitting them across files would make the private fields visible
//! crate-wide (`seeded`, in src/temp_index_seeded.rs, reads no field, only `make` and `path`).

use super::run_folder::RunFolder;
use super::VcsError;
use std::path::Path;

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

impl TempIndex {
    /// A fresh folder and the index path in it, no file yet (an empty index). Failed when the folder cannot be made
    /// (`RunFolder::make`) or its path is not UTF-8, since a run's env takes the path as text.
    pub(crate) fn make() -> Result<TempIndex, VcsError> {
        let folder = RunFolder::make()?;
        let path = folder.path().join("index");
        let Some(index) = path.to_str().map(str::to_owned) else {
            return Err(VcsError::Failed(format!("temporary index path is not UTF-8: {}", path.display()).into()));
        };
        Ok(TempIndex { _folder: folder, index })
    }

    /// The index file's path, inside the folder this `TempIndex` removes when dropped.
    pub(crate) fn path(&self) -> &Path {
        Path::new(&self.index)
    }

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
