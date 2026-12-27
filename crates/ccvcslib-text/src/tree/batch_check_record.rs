use crate::is_full_revision_id;
use ccvcslib_data::VcsError;

pub fn batch_check_record(stdout: &[u8]) -> Result<Option<(String, u64)>, VcsError> {
    let unreadable = || VcsError::Failed("cat-file: unreadable record".into());
    let record = stdout.strip_suffix(b"\0").ok_or_else(unreadable)?;
    if record.contains(&0) {
        return Err(unreadable());
    }
    if record.ends_with(b" missing") {
        return Ok(None);
    }

    let header = std::str::from_utf8(record).map_err(|_| unreadable())?;
    let (id, rest) = header.split_once(' ').ok_or_else(unreadable)?;
    if !is_full_revision_id(id) {
        return Err(unreadable());
    }
    if rest == "submodule" {
        return Ok(Some((rest.into(), 0)));
    }
    let (kind, size) = rest.split_once(' ').ok_or_else(unreadable)?;
    if kind.is_empty()
        || !kind.bytes().all(|byte| byte.is_ascii_lowercase())
        || !size.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(unreadable());
    }
    Ok(Some((kind.to_owned(), size.parse().map_err(|_| unreadable())?)))
}
