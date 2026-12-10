//! `not_a_folder`: whether the folder git would start in does not exist or is not a folder, read from its metadata.

use std::io::ErrorKind;

/// True when `found` (`std::fs::metadata(dir).map(|m| m.is_dir())`, taken by the caller) says `dir` is not a folder:
/// it is something else (a file), or it is missing (NotFound, which a link to nothing also gives, since metadata
/// follows links; NotADirectory, when a part of its path is a file). Any other error (a folder git may not enter, say)
/// is false: whether git can start there is then git's start to decide, and a start that fails answers Unavailable.
pub(crate) fn not_a_folder(found: std::io::Result<bool>) -> bool {
    match found {
        Ok(is_dir) => !is_dir,
        Err(error) => matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory),
    }
}
