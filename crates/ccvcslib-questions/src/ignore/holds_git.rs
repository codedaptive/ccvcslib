use ccvcslib_run_api::GitFiles;
use std::path::Path;

pub(crate) fn holds_git(files: &impl GitFiles, folder: &Path) -> bool {
    files.kind(&folder.join(".git"), false).is_ok()
}
