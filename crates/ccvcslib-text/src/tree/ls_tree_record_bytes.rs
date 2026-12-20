//! `ls_tree_record_bytes`: one record of `git ls-tree -z` split into its four fields, the path kept as git's bytes.

use ccvcslib_data::VcsError;

/// One record `<mode> SP <type> SP <id> TAB <path>` (its NUL already cut) as `(mode, type, id, path)`. With `-z` the
/// path is git's bytes unquoted, so the first tab ends the header and the path is answered as those bytes, never
/// judged as UTF-8: a caller that compares paths compares bytes, so a non-UTF-8 name is still found. The header must
/// be UTF-8. A record without a tab, three header fields, an id or a path is Failed naming the record. The mode and
/// id are not judged here: each parser maps the mode and checks the id its own way.
pub(crate) fn ls_tree_record_bytes(bytes: &[u8]) -> Result<(&str, &str, &str, &[u8]), VcsError> {
    let bad = || VcsError::Failed(format!("ls-tree record {:?}", String::from_utf8_lossy(bytes)).into());
    let tab = bytes.iter().position(|byte| *byte == b'\t').ok_or_else(bad)?;
    let header = std::str::from_utf8(&bytes[..tab]).map_err(|_| bad())?;
    let path = &bytes[tab + 1..];
    let [mode, kind, id] = header.split(' ').collect::<Vec<_>>()[..] else { return Err(bad()) };
    if id.is_empty() || path.is_empty() {
        return Err(bad());
    }
    Ok((mode, kind, id, path))
}
