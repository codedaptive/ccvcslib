//! `git_working_copy_changes`: a working copy's changed, untracked and conflicted paths.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::parse_working_copy_changes::parse_working_copy_changes;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError, WorkingCopyChanges};
use std::path::Path;

/// `git status --porcelain=v2 -z --untracked-files=all --no-renames` in `dir`, read by `parse_working_copy_changes`. No
/// pathspec, so it covers the whole working copy from any folder of it, and porcelain paths are relative to its top.
/// `-z` prints paths unquoted, spaces and line breaks kept; `--untracked-files=all` names each untracked file, not its
/// folder; `--no-renames` gives a staged rename as its old path deleted and its new path added, whatever the user's
/// rename settings, so both are in `changed`. Ignored files are not listed (no `--ignored`). Outside a working copy
/// NotAWorkingCopy; any other git error Failed. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`)
/// before the subcommand, as every read of questions 31 and after passes it, `GIT_ENV_STORED` and `GIT_READ_ENV`, so
/// HEAD's tree is the stored one. Status leaves the index untouched through `GIT_OPTIONAL_LOCKS=0` (`git_env_sets`),
/// not the config.
pub(crate) fn git_working_copy_changes(policy: GitEnvPolicy, dir: &Path) -> Result<WorkingCopyChanges, VcsError> {
    let command = ["status", "--porcelain=v2", "-z", "--untracked-files=all", "--no-renames"];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let reply = git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded);
    parse_working_copy_changes(&reply_bytes(reply)?)
}
