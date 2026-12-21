use super::git_lineage_checked_out;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitFiles, GitRun};
use std::path::Path;

pub(crate) fn git_lineage_head(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Option<(Option<String>, Revision)>, VcsError> {
    let Some((branch, revision)) = git_lineage_checked_out(run, files, policy, dir)? else {
        return Ok(None);
    };
    let commit = revision.ok_or_else(|| VcsError::Failed("no commit".into()))?;
    Ok(Some((branch, commit)))
}
