//! `git_move_working_copy`: question 62, moving a working copy's index and files from one tree to another.
//! Its answers before git runs are covered by git_move_working_copy_tests.rs; what git does by
//! tests/vcs/git_vcs_working_copy_writes.rs.

use super::git_check_tree::git_check_tree;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_move_refusal_paths::git_move_refusal_paths;
use super::git_reply::GitReply;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_with_input::git_run_with_input;
use super::locks_left_after::locks_left_after;
use super::read_move_refusal::read_move_refusal;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, MoveOutcome, Revision, VcsError};
use std::path::{Path, PathBuf};

/// Moves `dir`'s working copy's index and files from tree `from` to tree `to`, keeping local edits to paths the move
/// leaves alone; HEAD never moves. Before anything else: `git_check_tree` on `from`, then on `to` (Failed("not a
/// revision id") before any run, Failed("not a tree id") for an id of anything but a tree). Then three runs in `dir`,
/// each with `GIT_ENV_STORED` and no time limit. The refresh, `update-index -q --unmerged --refresh`, writes only the
/// index's stat data, so a file only touched (same bytes, new mtime) is not taken for a local edit; its failure is
/// `reply_error`'s. The check, `read-tree --no-sparse-checkout -n -m -u --end-of-options <from> <to>`, is a dry run
/// with git's plain check whatever the partial settings: in a partial copy the move alone only warns about an
/// untracked, not ignored file at a path it adds in the cone and writes over it, and leaves one outside the cone;
/// the check refuses such a file in either place. The move is `read-tree -m -u --end-of-options <from> <to>`; exit 0
/// is Moved. A refusal of the check or the move is `read_tree`'s. Five runs when Moved; when Refused,
/// seven (refused by the check) or eight (by the move). An armed call reads its lock paths after the tree checks:
/// one run more in each count.
/// Lock paths: dir's own index.lock (`git_run_lock_paths`), named by `locks_left_after` for the refresh and the move,
/// not the check, when the call is stopped.
pub(crate) fn git_move_working_copy(
    policy: GitEnvPolicy,
    dir: &Path,
    from: &Revision,
    to: &Revision,
) -> Result<MoveOutcome, VcsError> {
    git_check_tree(policy, dir, from)?;
    git_check_tree(policy, dir, to)?;
    let locks = git_run_lock_paths(policy, dir, true, &[], false, false)?;
    let refresh = ["update-index", "-q", "--unmerged", "--refresh"];
    let run = || git_run_with_input(dir, &refresh, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    match locks_left_after(&locks, run) {
        GitReply::Ok(_) => {}
        failed => return Err(reply_error(failed)),
    }
    match read_tree(policy, dir, from, to, &["--no-sparse-checkout", "-n", "-m", "-u"], &[])? {
        MoveOutcome::Moved => read_tree(policy, dir, from, to, &["-m", "-u"], &locks),
        refused => Ok(refused),
    }
}

/// One `read-tree <flags> --end-of-options <from> <to>` run in `dir`. Exit 0 is Moved. A refusal (exit 128) whose
/// stderr `read_move_refusal` reads a path from is Refused with every path in the way (`git_move_refusal_paths`, three
/// reads): git stops at the first blocker, so its refusal names only that one. Any other failure is `reply_error`'s.
/// The run is wrapped in `locks_left_after` with `locks`: none for the dry run, which writes nothing.
fn read_tree(
    policy: GitEnvPolicy,
    dir: &Path,
    from: &Revision,
    to: &Revision,
    flags: &[&str],
    locks: &[PathBuf],
) -> Result<MoveOutcome, VcsError> {
    let args = [["read-tree"].as_slice(), flags, &["--end-of-options", &from.0, &to.0]].concat();
    let reply =
        locks_left_after(locks, || git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited));
    if let GitReply::Exit { status: Some(128), stderr, .. } = &reply {
        if let Some(named) = read_move_refusal(stderr) {
            return Ok(MoveOutcome::Refused { paths: git_move_refusal_paths(policy, dir, from, to, &named)? });
        }
    }
    match reply {
        GitReply::Ok(_) => Ok(MoveOutcome::Moved),
        refused => Err(reply_error(refused)),
    }
}
