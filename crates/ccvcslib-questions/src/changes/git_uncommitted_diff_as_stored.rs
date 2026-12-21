use ccvcslib_run_api::GitRun;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_text::GIT_READ_ENV;
use crate::git_tracked_diff;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git_tracked_diff` with no `-c` pin of its own, so the `core.fileMode` git uses in `dir` decides whether a change
/// of the executable bit alone shows. Every run gives `GIT_ENV_STORED` with `GIT_READ_ENV`: the spec's section 1,
/// rule 9 has every question read objects as stored, never as a replace ref or a graft shows them.
pub fn git_uncommitted_diff_as_stored(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<u8>, VcsError> {
    git_tracked_diff(run, policy, dir, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), &[])
}
