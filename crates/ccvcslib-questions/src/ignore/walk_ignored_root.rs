use ccvcslib_text::cannot_read;
use ccvcslib_data::IgnoreLevel;
use ccvcslib_text::path_from_bytes;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::{GitFiles, PathKind};
use std::path::{Path, PathBuf};

type Walk<F> = fn(&F, &Path, &[u8], &mut Vec<IgnoreLevel>, &mut Vec<Vec<u8>>) -> Result<(), VcsError>;

pub(crate) fn walk_ignored_root<F: GitFiles>(files: &F, dir: &Path, walk: Walk<F>) -> Result<Vec<PathBuf>, VcsError> {
    if files.kind(dir, true).map_err(|error| cannot_read(dir, error))? != PathKind::Folder {
        return Err(VcsError::Failed(format!("{} is not a folder", dir.display()).into()));
    }
    let mut found = Vec::new();
    walk(files, dir, &[], &mut Vec::new(), &mut found)?;
    found.sort();
    found.iter().map(|rel| path_from_bytes(rel)).collect()
}
