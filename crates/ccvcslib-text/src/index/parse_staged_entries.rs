use crate::path_from_bytes;
use ccvcslib_data::VcsError;
use std::path::PathBuf;

pub fn parse_staged_entries(output: &[u8]) -> Result<Vec<(PathBuf, bool, bool)>, VcsError> {
    let mut entries = Vec::new();
    for entry in output.split(|&byte| byte == 0) {
        let Some(tab) = entry.iter().position(|&byte| byte == b'\t') else { continue };
        entries.push((
            path_from_bytes(&entry[tab + 1..])?,
            entry.get(2..8) == Some(b"160000"),
            entry.first() == Some(&b'S'),
        ));
    }
    Ok(entries)
}
