use crate::own_git_dir;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitFiles;
use ccvcslib_text::cannot_read;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) fn read_sparse_file(files: &impl GitFiles, dir: &Path) -> Result<Option<(PathBuf, Vec<u8>)>, VcsError> {
    let git_dir = own_git_dir(files, dir).ok_or_else(|| VcsError::Failed("no .git of its own".into()))?;
    let file = git_dir.join("info").join("sparse-checkout");
    match files.read_bytes(&file) {
        Ok(bytes) => Ok(Some((file, bytes))),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(cannot_read(&file, error)),
    }
}
