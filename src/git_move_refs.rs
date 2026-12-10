//! `git_move_refs`: question 52, moving refs in one transaction.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_limit::GitLimit;
use super::git_ref_value::git_ref_value;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::is_at_expected::is_at_expected;
use super::label_env::label_env;
use super::locks_left_after::locks_left_after;
use super::reply_error::reply_error;
use super::update_refs_input::update_refs_input;
use super::{GitEnvPolicy, MoveRefsOutcome, OperationLabel, RefMove, VcsError};
use std::path::Path;

/// `git update-ref --stdin -z` in `dir`, one run with no time limit (stopped only by the caller's deadline or cancel
/// handle) that git applies as one transaction: every ref moves or none does. In order: no moves is Moved with no run
/// and no other check; then a refused label (`label_env`), then a refused input (`update_refs_input`), is Failed
/// before git runs. The run's env is `GIT_ENV_STORED` plus the label's pair, so the reference-transaction hook git
/// runs reads the label. Exit 0 is Moved, with no read. When git refuses,
/// a Failed reply (git's exit unknown) or an exit by a signal is Failed with no read-back, and a reply `reply_error`
/// reads as NotAWorkingCopy
/// or Unavailable is that; otherwise `stale_or_refusal` names the stale ref or carries git's refusal.
/// Lock paths: each moved ref's and packed-refs' (`git_run_lock_paths`), named by `locks_left_after` for the run alone.
pub(crate) fn git_move_refs(
    policy: GitEnvPolicy,
    dir: &Path,
    moves: &[RefMove],
    label: Option<&OperationLabel>,
) -> Result<MoveRefsOutcome, VcsError> {
    if moves.is_empty() {
        return Ok(MoveRefsOutcome::Moved);
    }
    let label = label_env(label)?;
    let input = update_refs_input(moves)?;
    let env: Vec<_> = GIT_ENV_STORED.into_iter().chain(label).collect();
    let args = ["update-ref", "--stdin", "-z"];
    let refs: Vec<String> = moves.iter().map(|movement| movement.name.clone()).collect();
    let locks = git_run_lock_paths(policy, dir, false, &refs, false, false)?;
    match locks_left_after(&locks, || git_run_with_input(dir, &args, policy, &env, Some(&input), GitLimit::Unlimited)) {
        GitReply::Ok(_) => Ok(MoveRefsOutcome::Moved),
        // Git was stopped with no exit reported, or a signal ended it: whether a ref moved is unknown, so no read-back
        // may call it Stale.
        unknown @ (GitReply::Failed(_) | GitReply::Exit { signal: Some(_), .. }) => Err(reply_error(unknown)),
        refused => match reply_error(refused) {
            refusal @ VcsError::Failed(_) => stale_or_refusal(policy, dir, moves, refusal),
            error => Err(error),
        },
    }
}

/// After git refused the transaction: each ref read back with `git_ref_value` in the order given, Stale naming the
/// first not at its expected value and reading no further; when every ref is at its expected value, git refused for
/// another reason (a held lock, a hook), so the answer is `refusal`, never Stale. A read's error is the answer.
fn stale_or_refusal(
    policy: GitEnvPolicy,
    dir: &Path,
    moves: &[RefMove],
    refusal: VcsError,
) -> Result<MoveRefsOutcome, VcsError> {
    for movement in moves {
        let current = git_ref_value(policy, dir, &movement.name, &[])?;
        if !is_at_expected(&movement.expected, current.as_ref()) {
            return Ok(MoveRefsOutcome::Stale { name: movement.name.clone() });
        }
    }
    Err(refusal)
}
