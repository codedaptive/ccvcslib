use super::lookup::{lookup, read};
use super::{tree, ScriptedGitFiles, Tree};
use crate::{GitFiles, GitFilesAsked as Asked, PathKind, ScriptedPath};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::MutexGuard;

fn paths(files: &ScriptedGitFiles, call: Asked) -> MutexGuard<'_, Tree> {
    let tree = files.paths.lock().unwrap_or_else(|error| error.into_inner());
    files.record(call);
    tree
}

fn resolve_links(tree: &Tree, path: &Path) -> io::Result<PathBuf> {
    let mut current = path.to_owned();
    'resolve: for _ in 0..=tree.len() {
        let mut prefix = PathBuf::new();
        let mut components = current.components();
        while let Some(component) = components.next() {
            prefix.push(component);
            if let Some(ScriptedPath::Link(next)) = tree.get(&prefix) {
                prefix.clone_from(next);
                prefix.extend(components);
                current = prefix;
                continue 'resolve;
            }
        }
        return Ok(current);
    }
    Err(io::Error::other("link cycle"))
}

impl GitFiles for ScriptedGitFiles {
    fn read_bytes(&self, path: &Path) -> io::Result<Vec<u8>> {
        read(&paths(self, Asked::ReadBytes(path.into())), path)
    }

    fn read_dir(&self, path: &Path) -> io::Result<Vec<PathBuf>> {
        match lookup(&paths(self, Asked::ReadDir(path.into())), path, true)? {
            ScriptedPath::Folder(entries) => Ok(entries.clone()),
            ScriptedPath::Unreachable(kind) => Err((*kind).into()),
            _ => Err(io::Error::other("not a folder")),
        }
    }

    fn kind(&self, path: &Path, follow: bool) -> io::Result<PathKind> {
        let tree = paths(self, Asked::Kind(path.into(), follow));
        Ok(match lookup(&tree, path, follow)? {
            ScriptedPath::File(_) | ScriptedPath::Refused(_) => PathKind::File,
            ScriptedPath::Folder(_) => PathKind::Folder,
            ScriptedPath::Link(_) => PathKind::Link,
            ScriptedPath::Other => PathKind::Other,
            ScriptedPath::Unreachable(kind) => return Err((*kind).into()),
        })
    }

    fn exists(&self, path: &Path) -> bool {
        lookup(&paths(self, Asked::Exists(path.into())), path, true)
            .is_ok_and(|entry| !matches!(entry, ScriptedPath::Unreachable(_)))
    }

    fn home(&self) -> Option<PathBuf> {
        self.record(Asked::Home);
        self.home.clone()
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut tree = paths(self, Asked::Write(path.into(), bytes.to_vec()));
        tree::write(&mut tree, path, bytes.to_vec())
    }

    fn copy(&self, from: &Path, to: &Path) -> io::Result<u64> {
        let mut tree = paths(self, Asked::Copy(from.into(), to.into()));
        tree::writable(&tree, to)?;
        let bytes = read(&tree, from)?;
        let count = u64::try_from(bytes.len()).map_err(io::Error::other)?;
        tree::write(&mut tree, to, bytes)?;
        Ok(count)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        tree::rename(&mut paths(self, Asked::Rename(from.into(), to.into())), from, to)
    }

    fn create_new(&self, path: &Path) -> io::Result<()> {
        tree::create(&mut paths(self, Asked::CreateNew(path.into())), path, ScriptedPath::File(vec![]))
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        tree::remove(&mut paths(self, Asked::RemoveFile(path.into())), path, false)
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        tree::create(&mut paths(self, Asked::CreateDir(path.into())), path, ScriptedPath::Folder(vec![]))
    }

    fn remove_dir_all(&self, path: &Path) -> io::Result<()> {
        tree::remove(&mut paths(self, Asked::RemoveDirAll(path.into())), path, true)
    }

    fn temp_dir(&self) -> PathBuf {
        self.record(Asked::TempDir);
        self.temp_dir.clone()
    }

    fn fresh_name(&self, dir: &Path, stem: &str) -> PathBuf {
        let tree = paths(self, Asked::FreshName(dir.into(), stem.into()));
        loop {
            let n = self.next_name.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = dir.join(format!("{stem}-{n}"));
            if !tree.contains_key(&path) {
                return path;
            }
        }
    }

    fn absolute(&self, path: &Path) -> io::Result<PathBuf> {
        self.record(Asked::Absolute(path.into()));
        if path.as_os_str().is_empty() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(self.cwd.join(path))
    }

    fn canonical(&self, path: &Path) -> io::Result<PathBuf> {
        let tree = paths(self, Asked::Canonical(path.into()));
        let resolved = resolve_links(&tree, path)?;
        match lookup(&tree, &resolved, false)? {
            ScriptedPath::Unreachable(kind) => Err((*kind).into()),
            _ => Ok(self.cwd.join(resolved)),
        }
    }
}
