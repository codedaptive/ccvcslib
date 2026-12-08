//! `is_partial_copy`: whether a working copy is a partial one, from its sparse setting.
//! No sibling unit tests: a ZUT uses only pure code for real (rule 11), and this runs git, so its tests are ZITs,
//! through its callers: tests/vcs/git_vcs_tree_writes.rs (`files_as_tree_*`),
//! tests/vcs/git_vcs_working_copy_writes.rs (`set_index_*`), the `commit_with_hooks_*` tests in
//! tests/vcs/git_vcs_commit_writes.rs and tests/vcs/git_vcs_sparse_off.rs (`sparse_off_*`).

use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// Whether `dir` is a partial copy: one `config --type=bool --get core.sparseCheckout` under `limit`, with `env`
/// and `config` (git options) then `GIT_READ_CONFIG` before its subcommand. "true" is partial; exit 1, git's answer
/// for a key that is not set, is not; any other failure is `reply_error`'s.
pub(crate) fn is_partial_copy(
    policy: GitEnvPolicy,
    dir: &Path,
    env: &[(&str, Option<&str>)],
    config: &[&str],
    limit: GitLimit,
) -> Result<bool, VcsError> {
    let read = ["config", "--type=bool", "--get", "core.sparseCheckout"];
    let args = [config, GIT_READ_CONFIG.as_slice(), &read].concat();
    match git_run_with_input(dir, &args, policy, env, None, limit) {
        GitReply::Ok(out) => Ok(String::from_utf8_lossy(&out).trim() == "true"),
        GitReply::Exit { status: Some(1), .. } => Ok(false),
        refused => Err(reply_error(refused)),
    }
}
