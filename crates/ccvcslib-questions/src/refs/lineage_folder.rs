use ccvcslib_data::VcsError;
use ccvcslib_run_api::{GitFiles, PathKind};
use std::path::Path;

pub(crate) fn lineage_folder(files: &impl GitFiles, dir: &Path) -> Result<(), VcsError> {
    match files.kind(dir, true) {
        Ok(PathKind::Folder) => Ok(()),
        _ => Err(VcsError::NotAWorkingCopy),
    }
}
