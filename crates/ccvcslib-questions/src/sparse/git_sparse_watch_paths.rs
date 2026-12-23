use crate::refs::git_dirs;
use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitFiles;
use ccvcslib_text::paths_once;
use std::path::{Path, PathBuf};

/// Returns the paths to watch for changes to the working copy's sparse set.
pub fn git_sparse_watch_paths(files: &impl GitFiles, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let (own, common) = git_dirs(files, dir)?;
    let exists = |path: &PathBuf| files.kind(path, false).is_ok();
    let info = own.join("info");
    let patterns = [info.join("sparse-checkout"), info].into_iter().find(exists);
    let index = own.join("index");
    let mut paths = vec![
        patterns.unwrap_or_else(|| own.clone()),
        if exists(&index) { index } else { own.clone() },
    ];
    paths.extend([common.join("config"), own.join("config.worktree")].into_iter().filter(exists));
    Ok(paths_once(paths))
}
