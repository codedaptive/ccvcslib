use crate::read_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_run_api::reply_utf8_line;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git rev-parse --absolute-git-dir` in `dir`, read by `reply_utf8_line` (one trailing line feed stripped, nothing
/// else): the absolute path of the store folder of `dir`'s own working copy, the main one's `.git` or a linked one's
/// `.git/worktrees/<name>`, as git prints it. An answer that is not UTF-8 is Failed, as `git_shared_store`'s is;
/// outside a repository NotAWorkingCopy. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the
/// subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub fn git_own_store(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<PathBuf, VcsError> {
    let args = ["rev-parse", "--absolute-git-dir"];
    let reply = run.reply(&read_request(dir, &args, policy))?;
    reply_utf8_line(reply).map(PathBuf::from)
}
