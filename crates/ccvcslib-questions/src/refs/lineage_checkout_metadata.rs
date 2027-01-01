use ccvcslib_data::{Revision, VcsError};
use ccvcslib_text::{is_full_revision_id, path_from_bytes};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

type LineageCheckout = (Option<String>, Option<Revision>);

pub(super) fn lineage_checkout_metadata(
    root: &Path,
    output: &[u8],
    main_dir: impl FnOnce() -> Result<Option<PathBuf>, VcsError>,
) -> Result<LineageCheckout, VcsError> {
    let body = output.strip_suffix(b"\0\0").ok_or_else(|| unreadable("a cut-off listing"))?;
    let fields: Vec<&[u8]> = body.split(|&byte| byte == 0).collect();
    let mut records = HashMap::new();
    for record in fields.split(|field| field.is_empty()) {
        let path = record.first()
            .and_then(|field| field.strip_prefix(b"worktree "))
            .filter(|path| !path.is_empty())
            .ok_or_else(|| unreadable("a record without a path"))?;
        if records.insert(path_from_bytes(path)?, record).is_some() {
            return Err(unreadable("two records for this working copy"));
        }
    }
    if let Some(record) = records.get(root) {
        return checkout(record);
    }
    let matched = main_dir()?.and_then(|dir| records.get(&dir));
    checkout(matched.ok_or_else(|| unreadable("no record for this working copy"))?)
}

fn checkout(record: &[&[u8]]) -> Result<LineageCheckout, VcsError> {
    let heads: Vec<&[u8]> = record.iter().filter_map(|field| field.strip_prefix(b"HEAD ")).collect();
    let states: Vec<&[u8]> = record
        .iter()
        .copied()
        .filter(|field| *field == b"detached" || field.starts_with(b"branch "))
        .collect();
    let ([head], [state]) = (heads.as_slice(), states.as_slice()) else {
        return Err(unreadable("no single HEAD and branch for this working copy"));
    };
    let revision = revision(head)?;
    match state.strip_prefix(b"branch ") {
        Some(name) => Ok((Some(short_name(name)?), revision)),
        None if revision.is_some() => Ok((None, revision)),
        None => Err(unreadable("a detached HEAD with no commit")),
    }
}

fn revision(head: &[u8]) -> Result<Option<Revision>, VcsError> {
    let id = std::str::from_utf8(head).ok().filter(|id| is_full_revision_id(id));
    let id = id.ok_or_else(|| unreadable("a HEAD that is not an object id"))?;
    Ok(id.bytes().any(|digit| digit != b'0').then(|| Revision(id.to_string())))
}

fn short_name(name: &[u8]) -> Result<String, VcsError> {
    let short = name.strip_prefix(b"refs/heads/")
        .ok_or_else(|| VcsError::Failed("HEAD names no branch git status can show".into()))?;
    std::str::from_utf8(short).ok().filter(|s| !s.is_empty()).map(str::to_owned)
        .ok_or_else(|| unreadable("HEAD names no branch under refs/heads/"))
}

fn unreadable(what: &str) -> VcsError {
    VcsError::Failed(format!("worktree list: {what}").into())
}
