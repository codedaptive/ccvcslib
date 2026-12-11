//! `GitGroup::new`: a group not yet joined.
//!
//! No sibling unit tests: `GitGroup`'s methods are tested together on macOS and Linux in `src/git_stop_tests.rs`.

use super::GitGroup;

impl GitGroup {
    /// A group not yet joined; `own` says whether the git is to get a group of its own. Not the signing run's
    /// (`session` false): `git_spawn_sets` sets that.
    pub(crate) fn new(own: bool) -> GitGroup {
        GitGroup {
            own,
            session: false,
            #[cfg(unix)]
            leader: None,
            #[cfg(windows)]
            job: None,
        }
    }
}
