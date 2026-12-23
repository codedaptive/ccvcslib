use crate::ignore::kept_length;
use ccvcslib_data::VcsError;
use std::path::Path;

/// Reads full sparse patterns in git's file order, naming `file` on invalid UTF-8.
pub fn read_sparse_patterns(file: &Path, bytes: &[u8]) -> Result<Vec<String>, VcsError> {
    let text = std::str::from_utf8(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes))
        .map_err(|_| VcsError::Failed(format!("not UTF-8: {}", file.display()).into()))?;
    Ok(text.split_terminator('\n')
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let line = line.strip_suffix('\r').unwrap_or(line);
            line[..kept_length(line.as_bytes())].to_owned()
        })
        .collect())
}
