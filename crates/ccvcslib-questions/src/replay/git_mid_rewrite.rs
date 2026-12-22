use crate::own_git_dir;
use ccvcslib_run_api::GitFiles;
use std::path::Path;

const GIT_LOCKS: [&str; 2] = ["index.lock", "HEAD.lock"];

pub fn git_mid_rewrite(files: &impl GitFiles, dir: &Path) -> bool {
    let Some(git_dir) = own_git_dir(files, dir) else { return false };
    GIT_LOCKS.iter().any(|lock| files.exists(&git_dir.join(lock)))
}
