use super::Tree;
use crate::ScriptedPath;
use std::io::{self, ErrorKind};
use std::path::Path;

pub(super) fn target<'a>(tree: &'a Tree, path: &'a Path) -> io::Result<&'a Path> {
    let mut current = path;
    for _ in 0..=tree.len() {
        match tree.get(current) {
            Some(ScriptedPath::Link(next)) => current = next,
            _ => return Ok(current),
        }
    }
    Err(io::Error::other("link cycle"))
}

pub(super) fn lookup<'a>(tree: &'a Tree, path: &Path, follow: bool) -> io::Result<&'a ScriptedPath> {
    let key = if follow { target(tree, path)? } else { path };
    if key.ancestors().skip(1).any(|parent| matches!(tree.get(parent), Some(ScriptedPath::File(_)))) {
        return Err(ErrorKind::NotADirectory.into());
    }
    tree.get(key).ok_or_else(|| ErrorKind::NotFound.into())
}

pub(super) fn read(tree: &Tree, path: &Path) -> io::Result<Vec<u8>> {
    match lookup(tree, path, true)? {
        ScriptedPath::File(bytes) => Ok(bytes.clone()),
        ScriptedPath::Refused(kind) | ScriptedPath::Unreachable(kind) => Err((*kind).into()),
        ScriptedPath::Other => Err(io::Error::other("not a file")),
        _ => Err(io::Error::other("is a folder")),
    }
}
