use crate::parse_untracked_entries;
use ccvcslib_data::VcsError;
use std::path::PathBuf;

pub fn listed_entries(stdout: &[u8]) -> Result<Vec<PathBuf>, VcsError> {
    let mut entries = parse_untracked_entries(stdout)?;
    entries.retain(|path| !matches!(path.as_os_str().as_encoded_bytes(), b"." | b"./"));
    Ok(entries)
}
