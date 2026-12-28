use crate::staged_listing;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use ccvcslib_run_api::GitRun;
use ccvcslib_text::parse_staged_entries;
use std::path::{Path, PathBuf};

pub fn git_nested_repositories(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    Ok(parse_staged_entries(&staged_listing(run, policy, dir)?)?
        .into_iter()
        .filter(|(_, is_gitlink, _)| *is_gitlink)
        .map(|(path, _, _)| path)
        .collect())
}
