use crate::{git_working_copy_root, git_worktree_link};
use ccvcslib_data::{GitEnvPolicy, VcsError, WorktreeLink};
use ccvcslib_run_api::{GitFiles, GitRun};
use std::path::{Path, PathBuf};

pub(crate) fn lineage_watch_root(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<PathBuf, VcsError> {
    match git_worktree_link(files, dir)? {
        WorktreeLink::Absent => git_working_copy_root(run, policy, dir),
        _ => Ok(dir.to_path_buf()),
    }
}
