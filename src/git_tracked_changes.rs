//! `git_tracked_changes`: whether tracked content below a folder differs from the checked-out commit.

use super::git_read_config::GIT_READ_CONFIG;
use super::git_run::git_run;
use super::reply_text::reply_text;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git status --porcelain -z --untracked-files=no -- .` in `dir`, bounded, with `GIT_READ_CONFIG`
/// (`-c diff.autoRefreshIndex=false`) before the subcommand: true when it prints any record, staged or unstaged
/// edits alike; `-- .` keeps it below `dir`, and `--untracked-files=no` leaves untracked files out. Status rather
/// than a diff against HEAD because, with `GIT_OPTIONAL_LOCKS=0` (`git_env_sets`), status writes no index and still
/// compares the content of a file whose stat data alone changed; with `diff.autoRefreshIndex` off a diff would name
/// it. The answer means the fork's `workingTreeMatchesHead`, negated (4fdda779
/// src/extensions/queries/blast/diff.ts:202-205).
/// A submodule whose only change is an untracked file inside it answers false (`--untracked-files=no` reaches into
/// submodules too); a tracked edit inside one answers true. On an unborn HEAD (no commit yet) status compares the
/// index with the empty tree, so any staged file answers true and nothing staged answers false.
pub(crate) fn git_tracked_changes(policy: GitEnvPolicy, dir: &Path) -> Result<bool, VcsError> {
    let command = ["status", "--porcelain", "-z", "--untracked-files=no", "--", "."];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    Ok(!reply_text(git_run(dir, &args, policy))?.is_empty())
}
