//! `git_write_paths_from`: question 63, named paths written from a tree into a working copy's index and files.
//! Its answers before git runs are covered by git_write_paths_from_tests.rs; what git writes by
//! tests/vcs/git_vcs_working_copy_writes.rs.

use super::git_check_tree::git_check_tree;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_with_input::git_run_with_input;
use super::locks_left_after::locks_left_after;
use super::parse_tree_entry::parse_tree_entry;
use super::prefetch_missing_blobs::prefetch_missing_blobs;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Writes each of `paths` from `tree` into `dir`'s index and files, over local edits, and removes no file. Before any
/// run, the first path that is empty or holds a NUL is Failed naming it; then `git_check_tree` refuses a `tree` that
/// is not the full id of a tree. No paths is Ok with no further run. Then, before anything is written,
/// `refuse_missing` checks every path; the first `tree` lacks is Failed `not in tree: <path>`. Then
/// `prefetch_missing_blobs` fetches, in a run of its own, the paths' blobs a partial clone lacks (one to four runs, and
/// the fetch's lock read when armed); its Failed returns before the restore, so nothing is written. Then one run,
/// `restore --overlay --source=<tree> --staged --worktree -- <paths...>`: `--overlay` is what keeps the files `tree`
/// lacks (restore's default is no-overlay). `GIT_LITERAL_PATHSPECS=1` makes each path name only itself (`a*` is not a
/// pattern), and after `--` a path starting with `-` is written as it is. All runs have `GIT_ENV_STORED` and no time
/// limit. An armed call reads its lock paths between the prefetch and the restore: one run more.
/// Lock paths: dir's own index.lock (`git_run_lock_paths`), named by `locks_left_after` for the restore when the call
/// is stopped.
pub(crate) fn git_write_paths_from(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    paths: &[String],
) -> Result<(), VcsError> {
    if let Some(path) = paths.iter().find(|path| path.is_empty() || path.contains('\0')) {
        return Err(VcsError::Failed(format!("not a usable path: {path:?}").into()));
    }
    git_check_tree(policy, dir, tree)?;
    if paths.is_empty() {
        return Ok(());
    }
    let env = [GIT_ENV_STORED.as_slice(), &[("GIT_LITERAL_PATHSPECS", Some("1"))]].concat();
    refuse_missing(policy, dir, tree, paths, &env)?;
    prefetch_missing_blobs(policy, dir, tree, paths, &env)?;
    let locks = git_run_lock_paths(policy, dir, true, &[], false, false)?;
    let source = format!("--source={}", tree.0);
    let command = ["restore", "--overlay", &source, "--staged", "--worktree", "--"];
    let args = command.into_iter().chain(paths.iter().map(String::as_str)).collect::<Vec<_>>();
    reply_bytes(locks_left_after(&locks, || git_run_with_input(dir, &args, policy, &env, None, GitLimit::Unlimited)))
        .map(|_| ())
}

/// One `-c diff.autoRefreshIndex=false ls-tree -z <tree> -- <paths...>` in `dir`, without `--full-tree` so each path
/// is read, and printed back, relative to `dir` as restore reads it; each path's record is found by
/// `parse_tree_entry`, and the first path with none is Failed `not in tree: <path>`. A path matches only a record of
/// exactly its spelling: git lists `.` and a folder written as `d/` by their contents and prints `./x` as `x`, so
/// `.`, `d/` and `./x` are Failed too.
fn refuse_missing(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    paths: &[String],
    env: &[(&str, Option<&str>)],
) -> Result<(), VcsError> {
    let command = [GIT_READ_CONFIG.as_slice(), &["ls-tree", "-z", &tree.0, "--"]].concat();
    let args = command.into_iter().chain(paths.iter().map(String::as_str)).collect::<Vec<_>>();
    let stdout = reply_bytes(git_run_with_input(dir, &args, policy, env, None, GitLimit::Unlimited))?;
    for path in paths {
        if parse_tree_entry(&stdout, path)?.is_none() {
            return Err(VcsError::Failed(format!("not in tree: {path}").into()));
        }
    }
    Ok(())
}
