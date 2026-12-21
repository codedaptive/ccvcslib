use crate::read_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_run_api::reply_utf8_line;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git rev-parse --git-common-dir` in `dir`, with one trailing line feed stripped and nothing else; git prints it
/// relative to `dir` unless it is absolute, so it is joined onto `dir` (not canonicalized). An empty answer, or one
/// that is not UTF-8, is Failed; outside a repository NotAWorkingCopy. The command of the fork's `gitCommonDirAsync`
/// (4fdda779 src/extensions/host/worktree-lifecycle/git.ts:207).
pub fn git_shared_store(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<PathBuf, VcsError> {
    reply_utf8_line(run.reply(&read_request(dir, &["rev-parse", "--git-common-dir"], policy))?).map(|line| dir.join(line))
}
