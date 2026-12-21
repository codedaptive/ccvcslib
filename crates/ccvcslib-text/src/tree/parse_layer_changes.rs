use crate::is_full_revision_id;
use super::kind_of_mode;
use ccvcslib_data::{LayerChange, LayerChangeKind, Revision, VcsError};

/// Reads raw NUL-delimited diff-tree records without rename detection.
pub fn parse_layer_changes(stdout: &[u8]) -> Result<Vec<LayerChange>, VcsError> {
    let text = String::from_utf8_lossy(stdout);
    let mut rest = text.as_ref();
    let mut changes = Vec::new();
    while !rest.is_empty() {
        let (header, tail) = rest.split_once('\0').ok_or_else(|| bad_record(rest))?;
        let (path, next) = tail.split_once('\0').ok_or_else(|| bad_record(header))?;
        let (kind, blob) = parse_header(header).filter(|_| !path.is_empty()).ok_or_else(|| bad_record(header))?;
        changes.push(LayerChange { path: path.to_owned(), kind, blob });
        rest = next;
    }
    Ok(changes)
}

fn parse_header(header: &str) -> Option<(LayerChangeKind, Option<Revision>)> {
    let mut fields = header.strip_prefix(':')?.split(' ');
    for mode in [fields.next()?, fields.next()?] {
        if mode != "000000" && kind_of_mode(mode).is_none() {
            return None;
        }
    }
    let src = fields.next().filter(|id| is_full_revision_id(id))?;
    let dst = fields.next().filter(|id| is_full_revision_id(id) && id.len() == src.len())?;
    let kind = match (fields.next()?, fields.next()) {
        ("A", None) => LayerChangeKind::Added,
        ("M" | "T", None) => LayerChangeKind::Modified,
        ("D", None) => return Some((LayerChangeKind::Deleted, None)),
        _ => return None,
    };
    Some((kind, Some(Revision(dst.to_owned()))))
}

fn bad_record(header: &str) -> VcsError {
    VcsError::Failed(format!("diff-tree record {header:?}").into())
}
