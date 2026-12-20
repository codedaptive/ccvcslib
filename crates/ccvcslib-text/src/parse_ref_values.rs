//! `parse_ref_values`: git's `<id><separator><name>` ref lines read as `RefValue`s.

use super::is_revision_id::is_revision_id;
use ccvcslib_data::{RefValue, Revision, VcsError};

/// One `RefValue` per `\n`-ended line of `stdout`, in git's order; empty output is no refs. `separator` is what git
/// puts between id and name: a space for `for-each-ref` and `show-ref`, a tab for `ls-remote`. Failed when the output
/// is not UTF-8 (a lossy name could not be given back to git), lacks its final newline, or has a line without the
/// separator, with an id that is not an object id, or with an empty name.
pub fn parse_ref_values(stdout: &[u8], separator: char) -> Result<Vec<RefValue>, VcsError> {
    let Ok(text) = std::str::from_utf8(stdout) else {
        return Err(VcsError::Failed("ref listing that is not UTF-8".into()));
    };
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let Some(body) = text.strip_suffix('\n') else {
        return Err(VcsError::Failed("ref listing without its final newline".into()));
    };
    body.split('\n').map(|line| ref_line(line, separator)).collect()
}

/// One line, its newline removed.
fn ref_line(line: &str, separator: char) -> Result<RefValue, VcsError> {
    line.split_once(separator)
        .filter(|(id, name)| is_revision_id(id) && !name.is_empty())
        .map(|(id, name)| RefValue { name: name.to_string(), id: Revision(id.to_string()) })
        .ok_or_else(|| VcsError::Failed(format!("not a ref line: {line:?}").into()))
}
