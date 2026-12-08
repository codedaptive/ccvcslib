//! `PrivateIndex`: the path of the private index file `git_fill_through_own_index` fills through.
//!
//! This file holds only the struct: `beside` lives in src/private_index_beside.rs and its `Drop` in
//! src/private_index_drop.rs. No sibling unit tests: it declares the type only.

use std::path::PathBuf;

/// The private index file's path; dropping it removes the file and its `.lock` when present.
pub(crate) struct PrivateIndex(pub(crate) PathBuf);
