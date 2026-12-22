//! `GitVcs`'s `Default`: the Lifecycle policy.

use crate::{GitEnvPolicy, GitVcs};

impl Default for GitVcs {
    fn default() -> Self {
        GitVcs { policy: GitEnvPolicy::Lifecycle }
    }
}
