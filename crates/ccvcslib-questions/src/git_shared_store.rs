//! `git_shared_store`: the git folder a working copy shares with its linked worktrees.

use ccvcslib_git_run::git_run;
use ccvcslib_run_api::reply_utf8_line;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git rev-parse --git-common-dir` in `dir`, with one trailing line feed stripped and nothing else; git prints it
/// relative to `dir` unless it is absolute, so it is joined onto `dir` (not canonicalized). An empty answer, or one
/// that is not UTF-8, is Failed; outside a repository NotAWorkingCopy. The command of the fork's `gitCommonDirAsync`
/// (4fdda779 src/extensions/host/worktree-lifecycle/git.ts:207).
pub fn git_shared_store(policy: GitEnvPolicy, dir: &Path) -> Result<PathBuf, VcsError> {
    reply_utf8_line(git_run(dir, &["rev-parse", "--git-common-dir"], policy)).map(|line| dir.join(line))
}
