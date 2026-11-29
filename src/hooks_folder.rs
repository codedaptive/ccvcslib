//! `HooksFolder`: where git runs a repository's hooks from, as question 47 (`hooks_folder`) answers it.

use std::path::PathBuf;

/// The folder a repository's hooks run from, and the setting that chose it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HooksFolder {
    /// The absolute folder git runs this repository's hooks from: the shared store's `hooks` unless `core.hooksPath`
    /// sets one; a relative value is resolved against the working copy's top (in a bare repository, its store).
    pub folder: PathBuf,
    /// The `core.hooksPath` value as written, None when it is not set, for a caller that refuses a relative one.
    pub configured: Option<String>,
}
