use ccvcslib_run_api::{GitFiles, PathKind};
use ccvcslib_text::user_home;
use std::env::var_os;
use std::path::{Path, PathBuf};
use std::{fs, io};

#[derive(Debug, Clone, Copy, Default)]
pub struct RealGitFiles;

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
}
