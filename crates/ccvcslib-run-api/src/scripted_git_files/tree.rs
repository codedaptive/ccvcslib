use super::child_names::child_names;
use super::implicit_folder::implicit_folder;
use super::lookup::lookup;
use super::resolve::resolve;
use super::Tree;
use crate::ScriptedPath::{self, File, Folder, Refused, Unreachable};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub(super) fn writable(tree: &Tree, path: &Path) -> io::Result<()> {
    match tree.get(path) {
        Some(Refused(kind) | Unreachable(kind)) => Err((*kind).into()),
        _ => Ok(()),
    }
}

fn parent(path: &Path) -> Option<&Path> {
    path.parent().filter(|p| !p.as_os_str().is_empty())
}

fn list(tree: &mut Tree, path: &Path) -> io::Result<()> {
    let Some(dir) = parent(path) else { return Ok(()) };
    if implicit_folder(tree, dir) {
        return Ok(());
    }
    let Some(Folder(entries)) = tree.get_mut(dir) else {
        return Err(ErrorKind::NotFound.into());
    };
    if !entries.iter().any(|entry| entry == path) {
        entries.push(path.to_owned());
    }
    Ok(())
}

fn unlist(tree: &mut Tree, path: &Path) {
    if let Some(Folder(entries)) = parent(path).and_then(|dir| tree.get_mut(dir)) {
        entries.retain(|entry| entry != path);
    }
}

fn reject_folder(tree: &Tree, dest: &Path) -> io::Result<()> {
    if matches!(tree.get(dest), Some(Folder(_))) || implicit_folder(tree, dest) {
        return Err(ErrorKind::IsADirectory.into());
    }
    Ok(())
}

fn reject_occupied(tree: &Tree, from: &Path, to: &Path) -> io::Result<()> {
    if to.starts_with(from) {
        return Err(ErrorKind::InvalidInput.into());
    }
    let listed = match tree.get(to) {
        Some(Folder(entries)) => !entries.is_empty(),
        Some(_) => return Err(ErrorKind::NotADirectory.into()),
        None => false,
    };
    if listed || child_names(tree, to).next().is_some() {
        return Err(ErrorKind::DirectoryNotEmpty.into());
    }
    Ok(())
}

pub(super) fn write(tree: &mut Tree, path: &Path, bytes: Vec<u8>) -> io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(ErrorKind::NotFound.into());
    }
    let dest = resolve(tree, path, true)?;
    writable(tree, &dest)?;
    reject_folder(tree, &dest)?;
    list(tree, &dest)?;
    tree.insert(dest, File(bytes));
    Ok(())
}

pub(super) fn create(tree: &mut Tree, path: &Path, entry: ScriptedPath) -> io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(ErrorKind::NotFound.into());
    }
    let key = resolve(tree, path, false)?;
    writable(tree, &key)?;
    if tree.contains_key(&key) || implicit_folder(tree, &key) {
        return Err(ErrorKind::AlreadyExists.into());
    }
    list(tree, &key)?;
    tree.insert(key, entry);
    Ok(())
}

pub(super) fn remove(tree: &mut Tree, path: &Path, folder: bool) -> io::Result<()> {
    let key = resolve(tree, path, false)?;
    writable(tree, &key)?;
    if matches!(lookup(tree, &key, false)?.1.as_ref(), Folder(_)) != folder {
        return Err(io::Error::other("wrong entry kind"));
    }
    unlist(tree, &key);
    if folder {
        tree.retain(|entry, _| !entry.starts_with(&key));
    } else {
        tree.remove(&key);
    }
    Ok(())
}

fn rekey(path: &Path, from: &Path, to: &Path) -> PathBuf {
    match path.strip_prefix(from) {
        Ok(rest) if rest.as_os_str().is_empty() => to.to_owned(),
        Ok(rest) => to.join(rest),
        Err(_) => path.to_owned(),
    }
}

pub(super) fn rename(tree: &mut Tree, from: &Path, to: &Path) -> io::Result<()> {
    let from: &Path = &resolve(tree, from, false)?;
    let to: &Path = &resolve(tree, to, false)?;
    writable(tree, from)?;
    writable(tree, to)?;
    let (_, source) = lookup(tree, from, false)?;
    if from == to {
        return Ok(());
    }
    let folder = matches!(source.as_ref(), Folder(_));
    if folder {
        reject_occupied(tree, from, to)?;
    } else {
        reject_folder(tree, to)?;
    }
    list(tree, to)?;
    unlist(tree, from);
    if folder {
        tree.remove(to);
    }
    let keys: Vec<_> = tree.keys().filter(|key| {
        **key == from || (folder && key.starts_with(from))
    }).cloned().collect();
    let moved: Vec<_> = keys.into_iter().filter_map(|key| {
        let mut entry = tree.remove(&key)?;
        if let Folder(children) = &mut entry {
            for child in children {
                *child = rekey(child, from, to);
            }
        }
        Some((rekey(&key, from, to), entry))
    }).collect();
    tree.extend(moved);
    Ok(())
}
