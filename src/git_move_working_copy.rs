//! `git_move_working_copy`: question 62, moving a working copy's index and files from one tree to another.
//! Its answers before git runs are covered by git_move_working_copy_tests.rs; what git does by
//! tests/vcs/git_vcs_working_copy_writes.rs.

use super::git_check_tree::git_check_tree;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_move_refusal_paths::git_move_refusal_paths;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::read_move_refusal::read_move_refusal;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, MoveOutcome, Revision, VcsError};
use std::path::Path;

/// Moves `dir`'s working copy's index and files from tree `from` to tree `to`, keeping local edits to paths the move
/// leaves alone; HEAD never moves. Before anything else: `git_check_tree` on `from`, then on `to` (Failed("not a
/// revision id") before any run, Failed("not a tree id") for an id of anything but a tree). Then one run, the gate
/// and the move together: `read-tree -m -u --end-of-options <from> <to>` with `GIT_ENV_STORED` and no time limit.
/// Exit 0 is Moved. A refusal (exit 128) whose stderr `read_move_refusal` reads a path from changes nothing and is
/// Refused with every path in the way (`git_move_refusal_paths`): git stops at the first blocker, so its refusal is
/// only the gate. Any other failure is `reply_error`'s. Three runs when Moved, six when Refused.
pub(crate) fn git_move_working_copy(
    policy: GitEnvPolicy,
    dir: &Path,
    from: &Revision,
    to: &Revision,
) -> Result<MoveOutcome, VcsError> {
    git_check_tree(policy, dir, from)?;
    git_check_tree(policy, dir, to)?;
    let args = ["read-tree", "-m", "-u", "--end-of-options", &from.0, &to.0];
    let reply = git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    if let GitReply::Exit { status: Some(128), stderr } = &reply {
        if let Some(named) = read_move_refusal(stderr) {
            return Ok(MoveOutcome::Refused { paths: git_move_refusal_paths(policy, dir, from, to, &named)? });
        }
    }
    match reply {
        GitReply::Ok(_) => Ok(MoveOutcome::Moved),
        refused => Err(reply_error(refused)),
    }
}
