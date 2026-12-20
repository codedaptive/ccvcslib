use ccvcslib_data::PathContent;
use ccvcslib_run_api::{GitFiles, PathKind};
use std::path::Path;

pub(crate) fn unhashed_content(files: &impl GitFiles, path: &Path) -> Option<PathContent> {
    match files.kind(path, false) {
        Err(_) => Some(PathContent::Missing),
        Ok(PathKind::Folder) => Some(PathContent::Folder),
        Ok(_) => None,
    }
}
