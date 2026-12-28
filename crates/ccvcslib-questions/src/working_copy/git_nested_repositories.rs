use crate::staged_listing;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::{GitFiles, GitRun};
use std::path::{Path, PathBuf};

pub fn git_nested_repositories(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Vec<PathBuf>, VcsError> {
    Ok(staged_listing(run, files, policy, dir)?
        .into_iter()
        .filter(|(_, is_gitlink, _)| *is_gitlink)
        .map(|(path, _, _)| path)
        .collect())
}
