//! `git_working_copy_changes`: a working copy's changed, untracked and conflicted paths.

use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_text::GIT_READ_ENV;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::parse_working_copy_changes;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, VcsError, WorkingCopyChanges};
use std::path::Path;

/// `git status --porcelain=v2 -z --untracked-files=all --no-renames` in `dir`, read by `parse_working_copy_changes`. No
/// pathspec, so it covers the whole working copy from any folder of it, and porcelain paths are relative to its top.
/// `-z` prints paths unquoted, spaces and line breaks kept; `--untracked-files=all` names each untracked file, not its
/// folder; `--no-renames` gives a staged rename as its old path deleted and its new path added, whatever the user's
/// rename settings, so both are in `changed`. Ignored files are not listed (no `--ignored`). Outside a working copy
/// NotAWorkingCopy; any other git error Failed. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`)
/// before the subcommand, as every read passes it, `GIT_ENV_STORED` and `GIT_READ_ENV`, so
/// HEAD's tree is the stored one. Status leaves the index untouched through `GIT_OPTIONAL_LOCKS=0` (`git_env_sets`),
/// not the config.
pub fn git_working_copy_changes(policy: GitEnvPolicy, dir: &Path) -> Result<WorkingCopyChanges, VcsError> {
    let command = ["status", "--porcelain=v2", "-z", "--untracked-files=all", "--no-renames"];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let reply = git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded);
    parse_working_copy_changes(&reply_bytes(reply)?)
}
