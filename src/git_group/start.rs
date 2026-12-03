//! `GitGroup::start`: setting a git's command up to start in its group.
//!
//! No sibling unit tests: `GitGroup`'s methods are tested together on macOS and Linux in `src/git_stop_tests.rs`.

use super::GitGroup;
use std::process::Command;

impl GitGroup {
    /// Sets `command` up to start its git in this group: on macOS and Linux, with `own`, as the leader of a new
    /// process group; otherwise unchanged.
    pub(crate) fn start(&self, command: &mut Command) {
        #[cfg(unix)]
        if self.own {
            std::os::unix::process::CommandExt::process_group(command, 0);
        }
        #[cfg(not(unix))]
        let _ = command;
    }
}
