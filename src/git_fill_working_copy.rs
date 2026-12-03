//! `git_fill_working_copy`: question 65, every file of a working copy's checked-out revision written.
//!
//! No sibling unit tests: nothing is refused before its runs, so every answer is git's; its ZIT is
//! `fill_working_copy_writes_every_file_even_after_choosing_paths` in tests/vcs/git_vcs_working_copy_writes.rs.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_with_input::git_run_with_input;
use super::locks_left_after::locks_left_after;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// Two runs in `dir`, each with `GIT_ENV_STORED` and no time limit. `read-tree --reset --no-sparse-checkout HEAD`
/// sets the index to HEAD's tree with no skip-worktree bit set, then `checkout-index -a -f
/// --ignore-skip-worktree-bits` writes every file and no index, so every file is on disk whatever the partial
/// settings (the settings themselves stay). One `read-tree --reset -u` is not enough: it keeps the skip-worktree bits an earlier
/// `choose_paths` set and leaves those files unwritten. Both work on a copy with no index file, as
/// `make_empty_working_copy` leaves one. git's refusal is `reply_bytes`'. An armed call reads its lock paths first:
/// one run more.
/// Lock paths: dir's own index.lock (`git_run_lock_paths`), named by `locks_left_after` for the read-tree when the
/// call is stopped. The checkout-index is not wrapped: without `-u` it writes no index, so no lock is its.
pub(crate) fn git_fill_working_copy(policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let run = |args: &[&str]| git_run_with_input(dir, args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    let locks = git_run_lock_paths(policy, dir, true, &[], false, false)?;
    reply_bytes(locks_left_after(&locks, || run(&["read-tree", "--reset", "--no-sparse-checkout", "HEAD"])))?;
    reply_bytes(run(&["checkout-index", "-a", "-f", "--ignore-skip-worktree-bits"])).map(|_| ())
}
