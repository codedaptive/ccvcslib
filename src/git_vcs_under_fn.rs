//! `GitVcs::under`: the same `GitVcs` with every call under a `CallControl`.

use super::{CallControl, GitVcs, GitVcsUnder};

impl GitVcs {
    /// This `GitVcs` (its policy kept) with each call under `control`: its deadline counted from the moment each
    /// method is called, its handle checked while the call waits or runs.
    pub fn under(&self, control: CallControl) -> GitVcsUnder {
        GitVcsUnder { vcs: *self, control }
    }
}
