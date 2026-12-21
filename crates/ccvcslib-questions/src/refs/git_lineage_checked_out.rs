use super::lineage_folder;
use crate::git_checked_out;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitFiles, GitRun};
use std::path::Path;

type LineageCheckout = (Option<String>, Option<Revision>);

pub(crate) fn git_lineage_checked_out(
    run: &impl GitRun,
    files: &impl GitFiles,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Option<LineageCheckout>, VcsError> {
    lineage_folder(files, dir)?;
    let head = match git_checked_out(run, policy, dir) {
        Err(VcsError::NotAWorkingCopy) => return Ok(None),
        answer => answer?,
    };
    let branch = head.branch.and_then(|name| name.strip_prefix("refs/heads/").map(str::to_owned));
    Ok(Some((branch, head.revision)))
}
