use super::RealGitFiles;
use ccvcslib_run_api::{GitFiles, PathKind};
use ccvcslib_text::user_home;
use std::env::var_os;
use std::path::{Path, PathBuf};
use std::{fs, io};

impl GitFiles for RealGitFiles {
    fn read_bytes(&self, path: &Path) -> io::Result<Vec<u8>> {
        fs::read(path)
    }

    fn read_dir(&self, path: &Path) -> io::Result<Vec<PathBuf>> {
        fs::read_dir(path)?.map(|entry| entry.map(|entry| entry.path())).collect()
    }

    fn kind(&self, path: &Path, follow: bool) -> io::Result<PathKind> {
        let metadata = if follow { fs::metadata(path)? } else { fs::symlink_metadata(path)? };
        if metadata.is_file() {
            return Ok(PathKind::File);
        }
        if metadata.is_dir() {
            return Ok(PathKind::Folder);
        }
        Ok(if metadata.is_symlink() { PathKind::Link } else { PathKind::Other })
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn home(&self) -> Option<PathBuf> {
        user_home(var_os("HOME"), var_os("USERPROFILE"))
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        fs::write(path, bytes)
    }

    fn copy(&self, from: &Path, to: &Path) -> io::Result<u64> {
        fs::copy(from, to)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }

    fn create_new(&self, path: &Path) -> io::Result<()> {
        fs::OpenOptions::new().write(true).create_new(true).open(path).map(drop)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        fs::create_dir(path)
    }

    fn remove_dir_all(&self, path: &Path) -> io::Result<()> {
        fs::remove_dir_all(path)
    }

    fn temp_dir(&self) -> PathBuf {
        std::env::temp_dir()
    }

    fn fresh_name(&self, dir: &Path, stem: &str) -> PathBuf {
        super::fresh_name::fresh_name(dir, stem)
    }

    fn absolute(&self, path: &Path) -> io::Result<PathBuf> {
        std::path::absolute(path)
    }

    fn canonical(&self, path: &Path) -> io::Result<PathBuf> {
        fs::canonicalize(path)
    }
}
