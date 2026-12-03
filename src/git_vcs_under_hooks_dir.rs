//! `GitVcsUnder::hooks_dir`: `GitVcs::hooks_dir` under the control.

use super::{GitVcsUnder, VcsError};
use std::path::{Path, PathBuf};

impl GitVcsUnder {
    /// `GitVcs::hooks_dir` run under this control: its answer, or `Stopped` when the control stops it.
    pub fn hooks_dir(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.run(|vcs| vcs.hooks_dir(dir))
    }
}
