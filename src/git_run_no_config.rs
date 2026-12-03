//! `git_run_no_config`: one bounded git run with no repository and no configuration file, in a fresh empty folder.
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are `message_trailers` in
//! `tests/vcs/git_vcs_tree_and_misc_reads.rs` and `message_with_trailers` in `tests/vcs/git_vcs_object_writes.rs`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::{GitEnvPolicy, VcsError};
use super::run_folder::RunFolder;
use std::path::Path;

/// git with `args` (and `input` on stdin), run bounded in a fresh empty folder under the system's temporary folder,
/// removed on every return, with `GIT_CEILING_DIRECTORIES` set to that folder's parent so git finds no repository,
/// and with every inherited source of configuration cut: no system file (`GIT_CONFIG_NOSYSTEM=1`), no user file
/// (`GIT_CONFIG_GLOBAL=/dev/null`), no injected config (`GIT_CONFIG_PARAMETERS` removed, `GIT_CONFIG_COUNT=0`), and
/// no inherited `GIT_DIR`, `GIT_WORK_TREE` or `GIT_COMMON_DIR` naming a repository; plus `GIT_ENV_STORED`, and
/// `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before `args`, for the write too (a `-c` value
/// reads no file); then `env` as the run's own variables: `git_message_trailers` (a read) passes `GIT_READ_ENV`;
/// `git_message_with_trailers` (a write) passes none. The reply is git's, unread; a run folder that cannot be made,
/// or whose parent is not UTF-8, is Failed before git runs.
pub(crate) fn git_run_no_config(
    policy: GitEnvPolicy,
    args: &[&str],
    input: Option<&[u8]>,
    env: &[(&str, Option<&str>)],
) -> Result<GitReply, VcsError> {
    let run = RunFolder::make()?;
    let parent = run.path().parent().and_then(Path::to_str);
    let parent = parent.ok_or_else(|| VcsError::Failed("temporary folder is not UTF-8".into()))?;
    let own = [
        ("GIT_CEILING_DIRECTORIES", Some(parent)),
        ("GIT_CONFIG_NOSYSTEM", Some("1")),
        ("GIT_CONFIG_GLOBAL", Some("/dev/null")),
        ("GIT_CONFIG_PARAMETERS", None),
        ("GIT_CONFIG_COUNT", Some("0")),
        ("GIT_DIR", None),
        ("GIT_WORK_TREE", None),
        ("GIT_COMMON_DIR", None),
    ];
    let env = [GIT_ENV_STORED.as_slice(), &own, env].concat();
    let args = [GIT_READ_CONFIG.as_slice(), args].concat();
    Ok(git_run_with_input(run.path(), &args, policy, &env, input, GitLimit::Bounded))
}
