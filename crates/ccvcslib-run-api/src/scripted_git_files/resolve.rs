use super::Tree;
use crate::ScriptedPath;
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

fn pop_parent(tree: &Tree, prefix: &mut PathBuf) -> io::Result<()> {
    if prefix.as_os_str().is_empty() || prefix.parent().is_none() {
        return Ok(());
    }
    match tree.get(prefix) {
        Some(ScriptedPath::Folder(_)) => {
            prefix.pop();
            Ok(())
        }
        Some(ScriptedPath::Unreachable(kind)) => Err((*kind).into()),
        Some(_) => Err(ErrorKind::NotADirectory.into()),
        None => Err(ErrorKind::NotFound.into()),
    }
}

const MAX_LINKS: usize = 40;

pub(super) fn resolve(tree: &Tree, path: &Path, follow_last: bool) -> io::Result<PathBuf> {
    let mut current = path.to_owned();
    'resolve: for _ in 0..=MAX_LINKS {
        let mut prefix = PathBuf::new();
        let mut components = current.components().peekable();
        while let Some(component) = components.next() {
            match component {
                Component::CurDir => continue,
                Component::ParentDir => pop_parent(tree, &mut prefix)?,
                Component::RootDir | Component::Prefix(_) => prefix.push(component),
                Component::Normal(name) => {
                    prefix.push(name);
                    if !follow_last && components.peek().is_none() {
                        continue;
                    }
                    let Some(ScriptedPath::Link(next)) = tree.get(&prefix) else { continue };
                    prefix.clone_from(next);
                    prefix.extend(components);
                    current = prefix;
                    continue 'resolve;
                }
            }
        }
        return Ok(prefix);
    }
    Err(io::Error::other("link cycle"))
}
