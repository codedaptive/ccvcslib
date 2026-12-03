//! `GitVcsUnder::release_tags`: `GitVcs::release_tags` under the control.

use super::{GitVcsUnder, VcsError};
use std::path::Path;

impl GitVcsUnder {
    /// `GitVcs::release_tags` run under this control: its answer, or `Stopped` when the control stops it.
    pub fn release_tags(&self, dir: &Path) -> Result<String, VcsError> {
        self.run(|vcs| vcs.release_tags(dir))
    }
}
