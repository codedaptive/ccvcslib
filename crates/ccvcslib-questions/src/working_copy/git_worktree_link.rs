use ccvcslib_text::common_dir;
use ccvcslib_text::gitdir_first_line;
use ccvcslib_text::normalize_by_name;
use ccvcslib_data::{VcsError, WorktreeLink};
use ccvcslib_run_api::{GitFiles, PathKind};
use std::io::ErrorKind;
use std::path::Path;

pub fn git_worktree_link(files: &impl GitFiles, dir: &Path) -> Result<WorktreeLink, VcsError> {
    let dot_git = dir.join(".git");
    if let Err(error) = files.kind(&dot_git, false) {
        return Ok(match error.kind() {
            ErrorKind::NotFound | ErrorKind::NotADirectory => WorktreeLink::Absent,
            _ => WorktreeLink::Unknown,
        });
    }
    match files.kind(&dot_git, true) {
        Ok(PathKind::Folder) => return Ok(WorktreeLink::Folder),
        Ok(PathKind::File) => {}
        _ => return Ok(WorktreeLink::Unknown),
    }
    let Ok(bytes) = files.read_bytes(&dot_git) else { return Ok(WorktreeLink::Unknown) };
    let Some(target) = gitdir_first_line(&bytes) else { return Ok(WorktreeLink::Unknown) };
    let admin = normalize_by_name(&dir.join(target));
    let common = files.read_bytes(&admin.join("commondir")).ok().and_then(|bytes| common_dir(&admin, &bytes));
    Ok(WorktreeLink::Linked { admin, common })
}
