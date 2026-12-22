use crate::git_worktree_link;
use ccvcslib_data::{VcsError, WorktreeLink};
use ccvcslib_run_api::GitFiles;
use std::path::{Path, PathBuf};

pub(crate) fn git_dirs(files: &impl GitFiles, dir: &Path) -> Result<(PathBuf, PathBuf), VcsError> {
    match git_worktree_link(files, dir)? {
        WorktreeLink::Folder => Ok((dir.join(".git"), dir.join(".git"))),
        WorktreeLink::Linked { admin, common } => Ok((admin.clone(), common.unwrap_or(admin))),
        WorktreeLink::Absent => Err(VcsError::Failed("no .git of its own".into())),
        WorktreeLink::Unknown => Err(VcsError::Failed(
            format!("not a git folder or link: {}", dir.join(".git").display()).into(),
        )),
    }
}
