use ccvcslib_run_api::GitRun;
use crate::git_check_tree;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::{GitLimit, GitRequest};
use crate::git_move_refusal_paths;
use ccvcslib_run_api::GitReply;
use ccvcslib_text::read_move_refusal;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{GitEnvPolicy, MoveOutcome, Revision, VcsError};
use std::path::{Path, PathBuf};

pub fn git_move_working_copy(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    from: &Revision,
    to: &Revision,
) -> Result<MoveOutcome, VcsError> {
    git_check_tree(run, policy, dir, from)?;
    git_check_tree(run, policy, dir, to)?;
    let locks = run.lock_paths(&crate::git_lock_request(policy, dir, true, &[], false, false, false))?;
    let refresh = ["update-index", "-q", "--unmerged", "--refresh"];
    let request = || run.reply(&GitRequest::new(dir, &refresh, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited));
    match run.locks_left_after(&locks, request).0? {
        GitReply::Ok(_) => {}
        failed => return Err(reply_error(failed)),
    }
    match read_tree(run, policy, dir, from, to, &["--no-sparse-checkout", "-n", "-m", "-u"], &[])? {
        MoveOutcome::Moved => read_tree(run, policy, dir, from, to, &["-m", "-u"], &locks),
        refused => Ok(refused),
    }
}

fn read_tree(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    from: &Revision,
    to: &Revision,
    flags: &[&str],
    locks: &[PathBuf],
) -> Result<MoveOutcome, VcsError> {
    let args = [["read-tree"].as_slice(), flags, &["--end-of-options", &from.0, &to.0]].concat();
    let reply =
        run.locks_left_after(locks, || run.reply(&GitRequest::new(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited))).0?;
    if let GitReply::Exit { status: Some(128), stderr, .. } = &reply {
        if let Some(named) = read_move_refusal(stderr) {
            return Ok(MoveOutcome::Refused { paths: git_move_refusal_paths(run, policy, dir, from, to, &named)? });
        }
    }
    match reply {
        GitReply::Ok(_) => Ok(MoveOutcome::Moved),
        refused => Err(reply_error(refused)),
    }
}
