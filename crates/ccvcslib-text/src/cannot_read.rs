//! `cannot_read`: the Failed answered when a file, folder or entry cannot be read.

use ccvcslib_data::VcsError;
use std::io;
use std::path::Path;

/// Failed("cannot read <path>: <error>"), naming the path that could not be read and why.
pub fn cannot_read(path: &Path, error: io::Error) -> VcsError {
    VcsError::Failed(format!("cannot read {}: {error}", path.display()).into())
}
