//! `git_sparse_off`: question 85, making a partial working copy whole and turning sparse checkout off for it.
//!
//! No sibling unit tests: nothing is refused before its runs, so every answer is git's; its ZITs are
//! tests/vcs/git_vcs_sparse_off.rs and the `sparse_off_names_index_and_config_locks` tests in
//! tests/vcs/git_vcs_under_locks.rs.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_fill_working_copy::git_fill_working_copy;
use super::git_is_sparse::git_is_sparse;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_with_input::git_run_with_input;
use super::is_partial_copy::is_partial_copy;
use super::locks_left_after::locks_left_after;
use super::reply_bytes::reply_bytes;
use super::reply_utf8_line::reply_utf8_line;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// Runs in `dir`, each with `GIT_ENV_STORED` and no time limit but `git_is_sparse`'s bounded read and the lock paths' bounded `rev-parse`: the read
/// `git -c diff.autoRefreshIndex=false rev-parse --git-path index` (a path relative to `dir` unless absolute); with no
/// index file there, `git_fill_working_copy`'s two runs (`read-tree --reset --no-sparse-checkout HEAD`,
/// `checkout-index -a -f -u --ignore-skip-worktree-bits`); with one, `is_partial_copy`'s read of `core.sparseCheckout`
/// and, when that is off, `git_is_sparse` (the index file, or its one bounded `ls-files` when the file cannot answer),
/// returning `Ok` with no run more when neither says partial; then `sparse-checkout disable`, which writes the files
/// the patterns left out, clears every skip-worktree bit and turns sparse checkout off, keeping local edits, deleted
/// files and untracked files. With no index file, four runs; with one, two to four (the rev-parse, the config read,
/// the `ls-files` only when the index file cannot answer, and `disable` unless the copy is whole); an armed call
/// reads its lock paths first, one run more, and with no index file the fill reads its own too.
/// The fill runs only with no index, as a copy made by `git_make_empty_working_copy` has: there `disable` alone has
/// no index to start from, while on a copy with an index the fill's `--reset` and `-f` would overwrite local edits;
/// the whole-copy check comes after the index read because `is_sparse` is false with no index, which would skip it.
/// A whole copy is left before `disable` because git's `disable` on one still writes `extensions.worktreeConfig`
/// into the shared config (seen on git 2.56). git's `disable` writes the files and the index before it turns the
/// setting off, so a stopped call leaves `core.sparseCheckout` true and the next call runs `disable` again and
/// finishes the work. git's refusal is `reply_bytes`'.
/// Lock paths, named by `locks_left_after` for the `sparse-checkout disable` run when the call is stopped:
/// `index.lock` and `config.worktree.lock` in dir's own git dir and `config.lock` in the common dir
/// (`git_run_lock_paths`), the config files `disable` writes; the fill names its own index.lock for both its runs;
/// the reads are not wrapped.
pub(crate) fn git_sparse_off(policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let mut locks = git_run_lock_paths(policy, dir, true, &[], false, true)?;
    // `ref_lock_paths` has no config.worktree option; the index lock it lists first sits in the own git dir.
    locks.extend(locks.first().and_then(|index| index.parent()).map(|own| own.join("config.worktree.lock")));
    let run = |args: &[&str]| git_run_with_input(dir, args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    if !dir
        .join(reply_utf8_line(run(&[GIT_READ_CONFIG.as_slice(), &["rev-parse", "--git-path", "index"]].concat()))?)
        .exists()
    {
        git_fill_working_copy(policy, dir)?;
    } else if !is_partial_copy(policy, dir, &GIT_ENV_STORED, &[], GitLimit::Unlimited)?
        && !git_is_sparse(policy, dir)?
    {
        return Ok(());
    }
    reply_bytes(locks_left_after(&locks, || run(&["sparse-checkout", "disable"]))).map(drop)
}
