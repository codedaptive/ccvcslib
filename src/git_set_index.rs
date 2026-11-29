//! `git_set_index`: question 61, a working copy's index set to a tree with its files untouched.
//! Its answers before git runs are covered by git_set_index_tests.rs; what git writes by
//! tests/vcs/git_vcs_working_copy_writes.rs.

use super::git_check_tree::git_check_tree;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::reply_bytes::reply_bytes;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Sets `dir`'s index to `tree`, its files untouched; a repeat gives the same index. Before anything is written,
/// `git_check_tree` refuses a `tree` that is not the full id of a tree. Then `read-tree -m --end-of-options <tree>`,
/// a one-tree merge: unlike a plain `read-tree`, it keeps the stat data and skip-worktree bits of entries that match.
/// Then `git -c diff.autoRefreshIndex=false config --type=bool --get core.sparseCheckout` says whether the copy is
/// partial ("true"; exit 1, git's answer for a key that is not set, is not partial; any other failure is
/// `reply_error`'s), and only a partial copy gets
/// `sparse-checkout reapply`, which marks the paths outside its cone skip-worktree again (on a full copy git refuses
/// it). Up to four runs, each with `GIT_ENV_STORED` and no time limit; git's refusal is `reply_error`'s.
pub(crate) fn git_set_index(policy: GitEnvPolicy, dir: &Path, tree: &Revision) -> Result<(), VcsError> {
    git_check_tree(policy, dir, tree)?;
    let run = |args: &[&str]| git_run_with_input(dir, args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    reply_bytes(run(&["read-tree", "-m", "--end-of-options", &tree.0]))?;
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
