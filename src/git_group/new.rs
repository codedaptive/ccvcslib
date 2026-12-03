//! `GitGroup::new`: a group not yet joined.
//!
//! No sibling unit tests: `GitGroup`'s methods are tested together on macOS and Linux in `src/git_stop_tests.rs`.

use super::GitGroup;

impl GitGroup {
    /// A group not yet joined; `own` says whether the git is to get a group of its own.
    pub(crate) fn new(own: bool) -> GitGroup {
        GitGroup {
            own,
            #[cfg(unix)]
            leader: None,
            #[cfg(windows)]
            job: None,
        }
    }
}
