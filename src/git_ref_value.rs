//! `git_ref_value`: the id one full ref points at.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_with_input::git_run_with_input;
use super::ref_value_reply::ref_value_reply;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git show-ref --verify --end-of-options <name>` in `dir`, read by `ref_value_reply`: the id `name` points at (a
/// symbolic ref's target's id), None when absent or corrupt. `--verify` takes only the exact name, never a short-name
/// lookup. A `name` not starting with `refs/` is Failed("not a full ref name") before git runs, which also keeps a name
/// starting with `-` from git. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand
/// and `GIT_ENV_STORED`, so the id is the stored one, then `env` as the run's own variables: question `ref_value` (a
/// read) passes `GIT_READ_ENV`; `git_put_on_branch` and `git_move_refs` (writes) pass none.
pub(crate) fn git_ref_value(
    policy: GitEnvPolicy,
    dir: &Path,
    name: &str,
    env: &[(&str, Option<&str>)],
) -> Result<Option<Revision>, VcsError> {
    if !name.starts_with("refs/") {
        return Err(VcsError::Failed("not a full ref name".into()));
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["show-ref", "--verify", "--end-of-options", name]].concat();
    let env = [GIT_ENV_STORED.as_slice(), env].concat();
    ref_value_reply(git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded), name)
}
