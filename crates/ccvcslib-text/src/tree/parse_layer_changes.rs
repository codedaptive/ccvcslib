use crate::is_full_revision_id;
use super::kind_of_mode;
use ccvcslib_data::{LayerChange, LayerChangeKind, Revision, VcsError};

pub fn parse_layer_changes(stdout: &[u8]) -> Result<Vec<LayerChange>, VcsError> {
    let mut fields = stdout.split_inclusive(|byte| *byte == 0);
    let mut changes = Vec::new();
    while let Some(field) = fields.next() {
        let header = field.strip_suffix(b"\0").ok_or_else(|| bad_record(field, None))?;
        let raw: &[u8] = fields.next().unwrap_or_default();
        let bad = || bad_record(header, Some(raw.strip_suffix(b"\0").unwrap_or(raw)));
        let path = raw.strip_suffix(b"\0").filter(|p| !p.is_empty()).ok_or_else(bad)?;
        let header = std::str::from_utf8(header).map_err(|_| bad())?;
        let path = std::str::from_utf8(path).map_err(|_| bad())?;
        let (kind, blob) = parse_header(header).ok_or_else(bad)?;
        changes.push(LayerChange { path: path.to_owned(), kind, blob });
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

fn bad_record(header: &[u8], path: Option<&[u8]>) -> VcsError {
    let record = match path {
        Some(path) => [header, b"\0", path].concat(),
        None => header.to_vec(),
    };
    VcsError::Failed(format!("diff-tree record {:?}", String::from_utf8_lossy(&record)).into())
}
