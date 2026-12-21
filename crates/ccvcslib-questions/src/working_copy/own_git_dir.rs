use crate::read_dot_git_entry;
use ccvcslib_data::DotGitEntry;
use ccvcslib_run_api::GitFiles;
use ccvcslib_text::gitdir_target;
use std::path::{Path, PathBuf};

pub(crate) fn own_git_dir(files: &impl GitFiles, dir: &Path) -> Option<PathBuf> {
    match read_dot_git_entry(files, dir) {
        DotGitEntry::Folder => Some(dir.join(".git")),
        DotGitEntry::Pointer(text) => gitdir_target(&text).map(|target| dir.join(target)),
        DotGitEntry::Absent => None,
    }
}
