//! `git_sparse_off`: question 85, making a partial working copy whole and turning sparse checkout off for it.
//!
//! No sibling unit tests: nothing is refused before its runs, so every answer is git's; its ZITs are
//! tests/vcs/git_vcs_sparse_off.rs and, in tests/vcs/git_vcs_under_locks.rs, the
//! `sparse_off_names_index_and_config_locks` tests and `sparse_off_repeat_after_stopped_fill_writes_every_file`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_fill_through_own_index::git_fill_through_own_index;
use super::git_is_sparse::git_is_sparse;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_lock_paths_full::git_run_lock_paths_full;
use super::git_run_with_input::git_run_with_input;
use super::is_partial_copy::is_partial_copy;
use super::locks_left_after::locks_left_after;
use super::reply_bytes::reply_bytes;
use super::reply_utf8_line::reply_utf8_line;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// Runs in `dir`, each with `GIT_ENV_STORED`. Bounded, as a write's own small reads: the lock paths' `rev-parse`, the
/// read `git -c diff.autoRefreshIndex=false rev-parse --git-path index` (a path relative to `dir` unless absolute),
/// `is_partial_copy`'s read of `core.sparseCheckout` and `git_is_sparse`'s `ls-files`. With no time limit: the fill's
/// two runs and `sparse-checkout disable`. With no index file there, `git_fill_through_own_index` fills the copy
/// through a private index in dir's own git dir (`read-tree --reset --no-sparse-checkout HEAD`, `checkout-index -a
/// -f -u --ignore-skip-worktree-bits`) and puts it in place as the index under `index.lock` only once every file is
/// written, so a stopped fill leaves no index and the next call fills again. With an index file, the config read
/// and, when that is off, `git_is_sparse` (the index file, or its one bounded `ls-files` when the file cannot answer)
/// decide: `Ok` with no run more when neither says partial. Then `sparse-checkout disable`, which writes the files the
/// patterns left out, clears every skip-worktree bit and turns sparse checkout off, keeping local edits, deleted files
/// and untracked files. With no index file, four runs (the rev-parse, read-tree, checkout-index, `disable`); with
/// one, two to four (the rev-parse, the config read, the `ls-files` only when the index file cannot answer, and
/// `disable` unless the copy is whole); an armed call reads its lock paths first, one run more.
/// The fill runs only with no index, as a copy made by `git_make_empty_working_copy` has: there `disable` alone has
/// no index to start from, while on a copy with an index the fill's `--reset` and `-f` would overwrite local edits;
/// the whole-copy check comes after the index read because `is_sparse` is false with no index, which would skip it.
/// A whole copy is left before `disable` because git's `disable` on one still writes `extensions.worktreeConfig`
/// into the shared config (seen on git 2.56). git's `disable` writes the files and the index before it turns the
/// setting off, so a stopped call leaves `core.sparseCheckout` true and the next call runs `disable` again and
/// finishes the work. git's refusal is `reply_bytes`'.
/// Lock paths (`git_run_lock_paths_full`), named by `locks_left_after` for the `disable` run only when the call is
/// stopped: `index.lock` and `config.worktree.lock` in dir's own git dir and `config.lock` in the common dir, the
/// files `disable` writes. A stop during the private fill names none, as none is held then; the reads are not
/// wrapped.
pub(crate) fn git_sparse_off(policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let locks = git_run_lock_paths_full(policy, dir, true, &[], false, true, true)?;
    let run = |args: &[&str], limit| git_run_with_input(dir, args, policy, &GIT_ENV_STORED, None, limit);
    let index_read = [GIT_READ_CONFIG.as_slice(), &["rev-parse", "--git-path", "index"]].concat();
    let index = dir.join(reply_utf8_line(run(&index_read, GitLimit::Bounded))?);
    if !index.exists() {
        git_fill_through_own_index(policy, dir, &index)?;
    } else if !is_partial_copy(policy, dir, &GIT_ENV_STORED, &[], GitLimit::Bounded)? && !git_is_sparse(policy, dir)? {
        return Ok(());
    }
    reply_bytes(locks_left_after(&locks, || run(&["sparse-checkout", "disable"], GitLimit::Unlimited))).map(drop)
}
