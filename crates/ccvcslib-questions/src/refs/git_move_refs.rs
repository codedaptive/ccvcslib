use ccvcslib_data::{GitEnvPolicy, MoveRefsOutcome, OperationLabel, RefMove, VcsError};
use ccvcslib_run_api::{GitLimit, GitLockPathsRequest, GitReply, GitRun, reply_error};
use ccvcslib_text::{GIT_ENV_STORED, is_at_expected, label_env, update_refs_input};
use crate::{git_ref_value, git_request};
use std::path::Path;

pub fn git_move_refs(
    run: &impl GitRun,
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
    let locks = run.lock_paths(&GitLockPathsRequest {
        policy,
        dir: dir.to_path_buf(),
        index: false,
        refs,
        shallow: false,
        config: false,
        config_worktree: false,
        control: None,
    })?;
    let request = git_request(dir, &args, policy, &env, Some(&input), GitLimit::Unlimited);
    let (reply, _) = run.locks_left_after(&locks, || run.reply(&request));
    match reply? {
        GitReply::Ok(_) => Ok(MoveRefsOutcome::Moved),
        unknown @ (GitReply::Failed(_) | GitReply::Exit { signal: Some(_), .. }) => Err(reply_error(unknown)),
        refused => match reply_error(refused) {
            refusal @ VcsError::Failed(_) => stale_or_refusal(run, policy, dir, moves, refusal),
            error => Err(error),
        },
    }
}

fn stale_or_refusal(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    moves: &[RefMove],
    refusal: VcsError,
) -> Result<MoveRefsOutcome, VcsError> {
    for movement in moves {
        let current = git_ref_value(run, policy, dir, &movement.name, &[])?;
        if !is_at_expected(&movement.expected, current.as_ref()) {
            return Ok(MoveRefsOutcome::Stale { name: movement.name.clone() });
        }
    }
    Err(refusal)
}
