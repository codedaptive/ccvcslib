use super::ScriptedGitFiles;
use crate::{GitFiles, PathKind, ScriptedPath};
use std::io;
use std::path::{Path, PathBuf};

impl GitFiles for ScriptedGitFiles {
    fn read_bytes(&self, path: &Path) -> io::Result<Vec<u8>> {
        match self.lookup(path, true)? {
            ScriptedPath::File(bytes) => Ok(bytes.clone()),
            ScriptedPath::Refused(kind) => Err((*kind).into()),
            _ => Err(io::Error::other("is a folder")),
        }
    }

    fn read_dir(&self, path: &Path) -> io::Result<Vec<PathBuf>> {
        match self.lookup(path, true)? {
            ScriptedPath::Folder(entries) => Ok(entries.clone()),
            _ => Err(io::Error::other("not a folder")),
        }
    }

    fn kind(&self, path: &Path, follow: bool) -> io::Result<PathKind> {
        Ok(match self.lookup(path, follow)? {
            ScriptedPath::File(_) | ScriptedPath::Refused(_) => PathKind::File,
            ScriptedPath::Folder(_) => PathKind::Folder,
            ScriptedPath::Link(_) => PathKind::Link,
        })
    }

    fn exists(&self, path: &Path) -> bool {
        self.lookup(path, true).is_ok()
    }

    fn home(&self) -> Option<PathBuf> {
        self.home.clone()
    }
}
