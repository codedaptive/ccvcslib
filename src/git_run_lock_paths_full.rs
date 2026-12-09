//! `git_run_lock_paths_full`: the lock files a write in a working copy takes, config.worktree's included, found by
//! asking git for its store folders.
//! It runs git, so it has no sibling unit tests; its ZITs are tests/vcs/git_vcs_under_locks.rs (the sparse_off rows).

use super::call_scope::CallScope;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::ref_lock_paths::ref_lock_paths;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// The absolute lock files (`ref_lock_paths`) a write in `dir` takes: the index's when `index`, each ref of `refs`
/// and packed-refs, shallow when `shallow`, config when `config`, and config.worktree in the own store folder when
/// `config_worktree`. Empty, with no git run, when the call armed on this thread has no deadline and no handle
/// (`CallScope::armed`: such a call is never stopped, so it notes no locks and keeps its git call count) or when
/// nothing is asked. Otherwise the store folders come from one bounded
/// `git rev-parse --absolute-git-dir --git-common-dir` in `dir`, `GIT_READ_CONFIG` before it, with `GIT_ENV_STORED`
/// alone: a write's own read, so no `GIT_READ_ENV` (spec 1).
pub(crate) fn git_run_lock_paths_full(
    policy: GitEnvPolicy,
    dir: &Path,
    index: bool,
    refs: &[String],
    shallow: bool,
    config: bool,
    config_worktree: bool,
) -> Result<Vec<PathBuf>, VcsError> {
    if !CallScope::armed() || (!index && refs.is_empty() && !shallow && !config && !config_worktree) {
        return Ok(Vec::new());
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--absolute-git-dir", "--git-common-dir"]].concat();
    let reply = git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded);
    let (own, common) = store_folders(dir, reply)?;
    Ok(ref_lock_paths(&own, &common, index, refs, shallow, config, config_worktree))
}

/// The two lines of the rev-parse reply, UTF-8 with one trailing line feed stripped: the own store folder as git
/// prints it, and the common one joined onto `dir` (git prints it relative to `dir` unless absolute) and made
/// absolute. A reply that is not two non-empty lines, or not UTF-8, is Failed; a refusal is `reply_error`'s
/// (outside a repository NotAWorkingCopy).
fn store_folders(dir: &Path, reply: GitReply) -> Result<(PathBuf, PathBuf), VcsError> {
    let GitReply::Ok(bytes) = reply else {
        return Err(reply_error(reply));
    };
    let text = String::from_utf8(bytes).map_err(|_| VcsError::Failed("answer is not UTF-8".into()))?;
    let lines = text.strip_suffix('\n').unwrap_or(&text);
    let Some((own, common)) =
        lines.split_once('\n').filter(|(own, common)| !own.is_empty() && !common.is_empty() && !common.contains('\n'))
    else {
        return Err(VcsError::Failed(format!("store folders: not two lines: {lines:?}").into()));
    };
    let common = std::path::absolute(dir.join(common))
        .map_err(|error| VcsError::Failed(format!("shared store folder: {error}").into()))?;
    Ok((PathBuf::from(own), common))
}
