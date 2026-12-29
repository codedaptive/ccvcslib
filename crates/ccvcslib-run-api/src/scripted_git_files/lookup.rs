use super::child_names::child_names;
use super::implicit_folder::implicit_folder;
use super::resolve::resolve;
use super::Tree;
use crate::ScriptedPath;
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub(super) fn lookup<'a>(
    tree: &'a Tree,
    path: &Path,
    follow: bool,
) -> io::Result<(PathBuf, Cow<'a, ScriptedPath>)> {
    let key = resolve(tree, path, follow)?;
    if key.ancestors().skip(1).any(|parent| matches!(tree.get(parent), Some(ScriptedPath::File(_)))) {
        return Err(ErrorKind::NotADirectory.into());
    }
    if let Some(entry) = tree.get(&key) {
        return Ok((key, Cow::Borrowed(entry)));
    }
    if path.as_os_str().is_empty() || !implicit_folder(tree, &key) {
        return Err(ErrorKind::NotFound.into());
    }
    let names: BTreeSet<_> = child_names(tree, &key).collect();
    let children = names.into_iter().map(PathBuf::from).collect();
    Ok((key, Cow::Owned(ScriptedPath::Folder(children))))
}

pub(super) fn read(tree: &Tree, path: &Path) -> io::Result<Vec<u8>> {
    match lookup(tree, path, true)?.1.as_ref() {
        ScriptedPath::File(bytes) => Ok(bytes.clone()),
        ScriptedPath::Refused(kind) | ScriptedPath::Unreachable(kind) => Err((*kind).into()),
        ScriptedPath::Other => Err(io::Error::other("not a file")),
        _ => Err(io::Error::other("is a folder")),
    }
}
