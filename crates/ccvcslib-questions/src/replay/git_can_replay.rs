use ccvcslib_run_api::GitRun;
use crate::git_replay_usage;
use ccvcslib_data::ReplayUsage;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

/// True when `git_replay_usage` answers Present, false when Missing; its Failed and Unavailable are passed on. It
/// writes nothing and checks no version.
pub fn git_can_replay(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<bool, VcsError> {
    Ok(matches!(git_replay_usage(run, policy, dir)?, ReplayUsage::Present { .. }))
}
