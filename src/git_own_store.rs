//! `git_own_store`: the store folder of a working copy's own.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::reply_utf8_line::reply_utf8_line;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git rev-parse --absolute-git-dir` in `dir`, read by `reply_utf8_line` (one trailing line feed stripped, nothing
/// else): the absolute path of the store folder of `dir`'s own working copy, the main one's `.git` or a linked one's
/// `.git/worktrees/<name>`, as git prints it. An answer that is not UTF-8 is Failed, as `git_shared_store`'s is;
/// outside a repository NotAWorkingCopy. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the
/// subcommand, `GIT_ENV_STORED` and `GIT_READ_ENV`.
pub(crate) fn git_own_store(policy: GitEnvPolicy, dir: &Path) -> Result<PathBuf, VcsError> {
    let args = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--absolute-git-dir"]].concat();
    let reply = git_run_with_input(dir, &args, policy, &[GIT_ENV_STORED.as_slice(), &GIT_READ_ENV].concat(), None, GitLimit::Bounded);
    reply_utf8_line(reply).map(PathBuf::from)
}
