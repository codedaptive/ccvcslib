use ccvcslib_run_api::GitRun;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_text::GIT_READ_ENV;
use crate::git_tracked_diff;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

const FILE_MODE_PIN: [&str; 2] = ["-c", "core.fileMode=true"];

/// `git_tracked_diff` with `GIT_ENV_STORED` and `GIT_READ_ENV` as every run's per-run variables and `FILE_MODE_PIN`
/// added to the diff's pins. Answers what Tensile's runners ask git for a repository's tracked changes against its
/// base revision.
pub fn git_uncommitted_diff(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<u8>, VcsError> {
    git_tracked_diff(run, policy, dir, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), &FILE_MODE_PIN)
}
