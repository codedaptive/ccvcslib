//! `git_can_replay`: whether this git has the replay command `replay_onto` runs.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZIT is `can_replay_reports_available` in
//! `tests/vcs/git_vcs_tree_writes.rs`.

use super::git_replay_usage::git_replay_usage;
use super::replay_usage::ReplayUsage;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// True when `git_replay_usage` answers Present, false when Missing; its Failed and Unavailable are passed on. It
/// writes nothing and checks no version.
pub(crate) fn git_can_replay(policy: GitEnvPolicy, dir: &Path) -> Result<bool, VcsError> {
    Ok(matches!(git_replay_usage(policy, dir)?, ReplayUsage::Present { .. }))
}
