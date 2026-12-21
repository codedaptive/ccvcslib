use ccvcslib_data::DotGitEntry;
use ccvcslib_run_api::{GitFiles, PathKind};
use std::path::Path;

pub(crate) fn read_dot_git_entry(files: &impl GitFiles, dir: &Path) -> DotGitEntry {
    let git_path = dir.join(".git");
    match files.kind(&git_path, true) {
        Ok(PathKind::Folder) => DotGitEntry::Folder,
        Ok(PathKind::File) => files.read_bytes(&git_path).map_or(DotGitEntry::Absent, |bytes| {
            DotGitEntry::Pointer(String::from_utf8_lossy(&bytes).into_owned())
        }),
        _ => DotGitEntry::Absent,
    }
}
