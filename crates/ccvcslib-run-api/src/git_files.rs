use crate::PathKind;
use std::io;
use std::path::{Path, PathBuf};

pub trait GitFiles {
    fn read_bytes(&self, path: &Path) -> io::Result<Vec<u8>>;
    fn read_dir(&self, path: &Path) -> io::Result<Vec<PathBuf>>;
    fn kind(&self, path: &Path, follow: bool) -> io::Result<PathKind>;
    fn exists(&self, path: &Path) -> bool;
    fn home(&self) -> Option<PathBuf>;
}
