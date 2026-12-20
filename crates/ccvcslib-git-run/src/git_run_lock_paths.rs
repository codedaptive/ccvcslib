//! `git_run_lock_paths`: the lock files a write in a working copy takes, found by asking git for its store folders.
//! It runs git, so it has no sibling unit tests; its ZITs are tests/vcs/git_vcs_under_locks.rs.

use super::git_run_lock_paths_full::git_run_lock_paths_full;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git_run_lock_paths_full` without config.worktree: the index's lock when `index`, each ref of `refs` and
/// packed-refs, shallow when `shallow` and config when `config`, with no git run when the call is unarmed or nothing
/// is asked. It stays for its callers, which never take config.worktree's lock; `git_run_lock_paths_full` is the
/// full form, config.worktree's lock included.
pub fn git_run_lock_paths(
    policy: GitEnvPolicy,
    dir: &Path,
    index: bool,
    refs: &[String],
    shallow: bool,
    config: bool,
) -> Result<Vec<PathBuf>, VcsError> {
    git_run_lock_paths_full(policy, dir, index, refs, shallow, config, false)
}
