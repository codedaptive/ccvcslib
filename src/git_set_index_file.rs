//! `git_set_index_file`: an index, `dir`'s own or the one a run's environment names, set to a tree with the files
//! untouched.
//! No sibling unit tests: its only refusals before git runs are `git_check_tree`'s, covered through
//! git_set_index_tests.rs, and everything else it does is git's runs, covered by
//! tests/vcs/git_vcs_working_copy_writes.rs and commit_with_hooks' ZITs in tests/vcs/git_vcs_commit_writes.rs.

use super::git_check_tree::git_check_tree;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::reply_bytes::reply_bytes;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Sets the index `env` names (a `GIT_INDEX_FILE` in it), else `dir`'s own, to `tree`, its files untouched; a repeat
/// gives the same index. Before anything is written, `git_check_tree` refuses a `tree` that is not the full id of a
/// tree. Then `read-tree --reset --end-of-options <tree>`, no `-u`: it never looks at the files, so local edits never
/// stop it and an unmerged index is set too, and unlike a plain `read-tree` it keeps the stat data and skip-worktree
/// bit of each entry `tree` leaves unchanged. Then
/// `git -c diff.autoRefreshIndex=false config --type=bool --get core.sparseCheckout` says whether the copy is partial
/// ("true"; exit 1, git's answer for a key that is not set, is not partial; any other failure is `reply_error`'s), and
/// only a partial copy gets `sparse-checkout reapply`, which marks the paths outside its cone skip-worktree again (on a
/// full copy git refuses it). Up to four runs, each with no time limit: `git_check_tree`'s with `GIT_ENV_STORED`, the
/// other three with `env` and `config` (git options such as `["-c", GIT_NO_HOOKS]`, placed before each one's
/// subcommand; `git_check_tree`'s `cat-file` writes no index and takes none); git's refusal is `reply_error`'s.
pub(crate) fn git_set_index_file(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    env: &[(&str, Option<&str>)],
    config: &[&str],
) -> Result<(), VcsError> {
    git_check_tree(policy, dir, tree)?;
    let run = |args: &[&str]| {
        git_run_with_input(dir, &[config, args].concat(), policy, env, None, GitLimit::Unlimited)
    };
    reply_bytes(run(&["read-tree", "--reset", "--end-of-options", &tree.0]))?;
    let read = [GIT_READ_CONFIG.as_slice(), &["config", "--type=bool", "--get", "core.sparseCheckout"]].concat();
    let partial = match run(&read) {
        GitReply::Ok(out) => String::from_utf8_lossy(&out).trim() == "true",
        GitReply::Exit { status: Some(1), .. } => false,
        refused => return Err(reply_error(refused)),
    };
    if partial {
        reply_bytes(run(&["sparse-checkout", "reapply"]))?;
    }
    Ok(())
}
