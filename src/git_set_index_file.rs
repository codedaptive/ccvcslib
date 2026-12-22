//! `git_set_index_file`: an index, `dir`'s own or the one a run's environment names, set to a tree with the files
//! untouched.
//! No sibling unit tests: its only refusals before git runs are `git_check_tree`'s, covered through
//! git_set_index_tests.rs, and everything else it does is git's runs, covered by
//! tests/vcs/git_vcs_working_copy_writes.rs and commit_with_hooks' ZITs in tests/vcs/git_vcs_commit_writes.rs.

use super::git_check_tree::git_check_tree;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_with_input::git_run_with_input;
use super::is_partial_copy::is_partial_copy;
use super::mark_outside_cone::mark_outside_cone;
use super::path_from_bytes::path_from_bytes;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Sets the index `env` names (a `GIT_INDEX_FILE` in it), else `dir`'s own, to `tree`, its files untouched; a repeat
/// gives the same index. `dir` is the working copy's top or any folder in it. Before anything is written,
/// `git_check_tree` refuses a `tree` that is not the full id of a tree. Then `read-tree --reset --end-of-options
/// <tree>`, no `-u`: it never looks at the files, so local edits never stop it and an unmerged index is set too, and
/// unlike a plain `read-tree` it keeps the stat data and skip-worktree bit of each entry `tree` leaves unchanged.
/// Then `is_partial_copy`; on a partial copy, `rev-parse --show-cdup` (read-only) names the working copy's top from
/// `dir`, and `mark_outside_cone` there, with only absent entries: each entry outside the cone with nothing at its
/// path on disk is marked skip-worktree, and one with anything there (a file, a symlink, a folder) is not, as git's
/// own sparse code, deciding presence with lstat, clears the bit for a present path. This step clears no bit (the
/// read itself drops the bit of each entry `tree` changes) and writes or removes no file (`sparse-checkout reapply`
/// would delete an out-of-cone file the index now tracks). Up to seven runs, each with no time limit:
/// `git_check_tree`'s with `GIT_ENV_STORED`, the others with `env` and `config` (git options such as `["-c",
/// GIT_NO_HOOKS]`, placed before each one's subcommand; `git_check_tree`'s `cat-file` writes no index and takes
/// none); git's refusal is `reply_error`'s, a top that is not UTF-8 off unix is `path_from_bytes`' Failed, and a path
/// whose presence cannot be read is `mark_outside_cone`'s Failed.
pub(crate) fn git_set_index_file(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    env: &[(&str, Option<&str>)],
    config: &[&str],
) -> Result<(), VcsError> {
    git_check_tree(policy, dir, tree)?;
    let run = |args: &[&str]| git_run_with_input(dir, &[config, args].concat(), policy, env, None, GitLimit::Unlimited);
    reply_bytes(run(&["read-tree", "--reset", "--end-of-options", &tree.0]))?;
    if !is_partial_copy(policy, dir, env, config, GitLimit::Unlimited)? {
        return Ok(());
    }
    let cdup = reply_bytes(run(&[GIT_READ_CONFIG.as_slice(), &["rev-parse", "--show-cdup"]].concat()))?;
    mark_outside_cone(
        policy,
        &dir.join(path_from_bytes(cdup.strip_suffix(b"\n").unwrap_or(&cdup))?),
        env,
        config,
        GitLimit::Unlimited,
        true,
    ).map(drop)
}
