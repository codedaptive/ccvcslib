use super::{folder_entries, holds_git, read_ignore_level, walk_ignored_root};
use ccvcslib_data::{IgnoreLevel, VcsError};
use ccvcslib_run_api::GitFiles;
use ccvcslib_text::levels_exclude;
use std::path::{Path, PathBuf};

pub fn git_folder_ignored_folders(files: &impl GitFiles, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    walk_ignored_root(files, dir, walk)
}

fn walk(files: &impl GitFiles, folder: &Path, rel: &[u8], levels: &mut Vec<IgnoreLevel>, found: &mut Vec<Vec<u8>>) -> Result<(), VcsError> {
    levels.push(read_ignore_level(files, folder, rel)?);
    for (path, child_rel, is_folder) in folder_entries(files, folder, rel)? {
        if !is_folder {
            continue;
        }
        if levels_exclude(levels, &child_rel, true) {
            found.push(child_rel);
        } else if !holds_git(files, &path) {
            walk(files, &path, &child_rel, levels, found)?;
        }
    }
    levels.pop();
    Ok(())
}
