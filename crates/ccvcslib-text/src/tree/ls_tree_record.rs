use ccvcslib_data::VcsError;

type Fields<'a> = (&'a str, &'a str, &'a str, &'a str, &'a str);

pub(crate) fn ls_tree_record(bytes: &[u8]) -> Result<Fields<'_>, VcsError> {
    let bad = || VcsError::Failed(format!("ls-tree record {:?}", String::from_utf8_lossy(bytes)).into());
    let tab = bytes.iter().position(|byte| *byte == b'\t').ok_or_else(bad)?;
    let header = std::str::from_utf8(&bytes[..tab]).map_err(|_| bad())?;
    let path = std::str::from_utf8(&bytes[tab + 1..]).map_err(|_| bad())?;
    let mut fields = header.splitn(4, ' ');
    let mode = fields.next().ok_or_else(bad)?;
    let kind = fields.next().ok_or_else(bad)?;
    let id = fields.next().ok_or_else(bad)?;
    let size = fields.next().ok_or_else(bad)?.trim_start_matches(' ');
    if id.is_empty() || path.is_empty() || size.is_empty() || size.contains(' ') {
        return Err(bad());
    }
    Ok((mode, kind, id, size, path))
}
