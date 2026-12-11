//! `git_choose_paths`: question 66, setting the folders a partial working copy holds and writing them.
//! Its answers before git runs are covered by git_choose_paths_tests.rs; what git writes by
//! tests/vcs/git_vcs_working_copy_writes.rs.

use super::check_cone_paths::check_cone_paths;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_with_input::git_run_with_input;
use super::locks_left_after::locks_left_after;
use super::reply_bytes::reply_bytes;
use super::reply_utf8_line::reply_utf8_line;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// Sets `dir`'s working copy to hold `paths` (cone mode; no paths holds only the top-level files) and writes them.
/// Before anything runs: `check_cone_paths`' refusal. Then, in `dir` with no time limit, `GIT_ENV_STORED` and
/// `GIT_LITERAL_PATHSPECS=1`: `sparse-checkout set --cone -- <paths...>`; then the read
/// `git -c diff.autoRefreshIndex=false rev-parse --git-path index` (a path relative to `dir` unless absolute), and
/// only when no index file is there, `read-tree -m -u HEAD`. A copy made by `git_make_empty_working_copy` has no
/// index, so `set` writes nothing there; the read-tree fills the index from HEAD, marks the paths outside the cone
/// skip-worktree and writes the cone's files. With an index, `set` writes the cone itself and keeps staged changes,
/// which the read-tree would reset, so it never runs there. Up to three runs, and one more for an armed call's
/// lock-path read first; git's refusal is Failed with its exit code and words, Unavailable when there is no git;
/// Failed too when git cannot be started.
/// Lock paths: dir's own index.lock (`git_run_lock_paths`), named by `locks_left_after` for the `sparse-checkout set`
/// and `read-tree` runs (not the rev-parse read) when the call is stopped.
pub(crate) fn git_choose_paths(policy: GitEnvPolicy, dir: &Path, paths: &[String]) -> Result<(), VcsError> {
    check_cone_paths(paths)?;
    let locks = git_run_lock_paths(policy, dir, true, &[], false, false)?;
    let env: Vec<_> = std::iter::once(("GIT_LITERAL_PATHSPECS", Some("1"))).chain(GIT_ENV_STORED).collect();
    let run = |args: &[&str]| git_run_with_input(dir, args, policy, &env, None, GitLimit::Unlimited);
    let names = paths.iter().map(String::as_str);
    reply_bytes(locks_left_after(&locks, || {
        run(&["sparse-checkout", "set", "--cone", "--"].into_iter().chain(names).collect::<Vec<_>>())
    }))?;
    let index = reply_utf8_line(run(&[GIT_READ_CONFIG.as_slice(), &["rev-parse", "--git-path", "index"]].concat()))?;
    if dir.join(index).exists() {
        return Ok(());
    }
    reply_bytes(locks_left_after(&locks, || run(&["read-tree", "-m", "-u", "HEAD"]))).map(drop)
}
