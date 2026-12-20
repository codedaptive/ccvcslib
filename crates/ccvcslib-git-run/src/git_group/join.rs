//! `GitGroup::join`: recording the group a started git runs in.
//!

use super::GitGroup;
#[cfg(windows)]
use crate::windows_job::WindowsJob;
use std::process::Child;

impl GitGroup {
    /// Records the group `child`, just started from `start`'s command, runs in: with `own` or `session`, on macOS and
    /// Linux its own pid as the group's leader (a session's leader leads its process group too), on Windows a job
    /// object made around it (`WindowsJob::around`, None when one cannot be made, and the git is then stopped alone).
    pub fn join(&mut self, child: &Child) {
        if !self.own && !self.session {
            return;
        }
        #[cfg(unix)]
        {
            self.leader = Some(child.id());
        }
        #[cfg(windows)]
        {
            self.job = WindowsJob::around(child);
        }
    }
}
