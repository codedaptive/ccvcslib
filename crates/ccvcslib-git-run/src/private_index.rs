//! `PrivateIndex`: the path of the private index file `git_fill_through_own_index` fills through.
//!

use std::path::PathBuf;

/// The private index file's path; dropping it removes the file and its `.lock` when present.
pub(crate) struct PrivateIndex(pub(crate) PathBuf);
