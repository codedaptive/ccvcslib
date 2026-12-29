use super::Tree;
use crate::ScriptedPath;
use std::ffi::OsStr;
use std::io::{self, ErrorKind};
use std::ops::ControlFlow;
use std::path::{Component, Path, PathBuf};

const MAX_LINKS: usize = 40;

fn names_folder(path: &Path) -> bool {
    let bytes = path.as_os_str().as_encoded_bytes();
    let bytes = bytes.strip_suffix(b".").unwrap_or(bytes);
    bytes.last().is_some_and(|&byte| std::path::is_separator(char::from(byte)))
}

fn ascend(prefix: &mut PathBuf) {
    match prefix.components().next_back() {
        Some(Component::Normal(_)) => {
            prefix.pop();
        }
        Some(Component::RootDir) => {}
        _ => prefix.push(".."),
    }
}

pub(super) fn child_names<'a>(tree: &'a Tree, parent: &'a Path) -> impl Iterator<Item = &'a OsStr> {
    tree.keys().filter_map(move |key| {
        match key.strip_prefix(parent).ok()?.components().next()? {
            Component::Normal(name) => Some(name),
            _ => None,
        }
    })
}

pub(super) fn implicit_folder(tree: &Tree, key: &Path) -> bool {
    !tree.contains_key(key)
        && (key.as_os_str().is_empty() || child_names(tree, key).next().is_some())
}

fn link_at<'a>(
    tree: &'a Tree,
    path: &Path,
    last: bool,
    folder: bool,
) -> io::Result<Option<&'a PathBuf>> {
    match tree.get(path) {
        Some(ScriptedPath::Link(target)) => Ok(Some(target)),
        Some(ScriptedPath::File(_) | ScriptedPath::Refused(_) | ScriptedPath::Other)
            if !last || folder =>
        {
            Err(ErrorKind::NotADirectory.into())
        }
        Some(ScriptedPath::Unreachable(kind)) if !last => Err((*kind).into()),
        None if !last && !implicit_folder(tree, path) => {
            Err(ErrorKind::NotFound.into())
        }
        _ => Ok(None),
    }
}

fn walk(
    tree: &Tree,
    path: &Path,
    follow_last: bool,
    folder: bool,
) -> io::Result<ControlFlow<PathBuf, PathBuf>> {
    let mut prefix = PathBuf::new();
    let mut components = path.components().peekable();
    while let Some(component) = components.next() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => ascend(&mut prefix),
            Component::RootDir | Component::Prefix(_) => prefix.push(component),
            Component::Normal(name) => {
                prefix.push(name);
                let last = components.peek().is_none();
                if last && !follow_last && !folder {
                    continue;
                }
                if let Some(target) = link_at(tree, &prefix, last, folder)? {
                    let mut next = prefix.with_file_name(target);
                    next.extend(components);
                    return Ok(ControlFlow::Continue(next));
                }
            }
        }
    }
    Ok(ControlFlow::Break(prefix))
}

pub(super) fn resolve(tree: &Tree, path: &Path, follow_last: bool) -> io::Result<PathBuf> {
    let mut current = path.to_owned();
    let mut folder = false;
    for _ in 0..=MAX_LINKS {
        folder |= names_folder(&current);
        match walk(tree, &current, follow_last, folder)? {
            ControlFlow::Break(resolved) => return Ok(resolved),
            ControlFlow::Continue(next) => current = next,
        }
    }
    Err(io::Error::other("link cycle"))
}
