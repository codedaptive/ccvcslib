use crate::PathKind;
use std::io;
use std::path::{Path, PathBuf};

pub trait GitFiles {
    fn read_bytes(&self, path: &Path) -> io::Result<Vec<u8>>;
    fn read_dir(&self, path: &Path) -> io::Result<Vec<PathBuf>>;
    fn kind(&self, path: &Path, follow: bool) -> io::Result<PathKind>;
    fn exists(&self, path: &Path) -> bool;
    fn home(&self) -> Option<PathBuf>;
    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    fn copy(&self, from: &Path, to: &Path) -> io::Result<u64>;
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn create_new(&self, path: &Path) -> io::Result<()>;
    fn remove_file(&self, path: &Path) -> io::Result<()>;
    fn create_dir(&self, path: &Path) -> io::Result<()>;
    fn remove_dir_all(&self, path: &Path) -> io::Result<()>;
    fn temp_dir(&self) -> PathBuf;
    fn fresh_name(&self, dir: &Path, stem: &str) -> PathBuf;
    fn absolute(&self, path: &Path) -> io::Result<PathBuf>;
    fn canonical(&self, path: &Path) -> io::Result<PathBuf>;
}
