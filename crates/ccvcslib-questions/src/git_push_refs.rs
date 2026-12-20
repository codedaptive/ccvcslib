use ccvcslib_git_run::CallScope;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_run_api::GitReply;
use ccvcslib_git_run::git_run_lock_paths;
use ccvcslib_git_run::git_run_output;
use ccvcslib_git_run::git_run_with_input;
use ccvcslib_text::label_env;
use ccvcslib_git_run::locks_left_after;
use ccvcslib_text::push_tracking_refs;
use ccvcslib_text::push_refs_args;
use super::read_push_records::read_push_records;
use ccvcslib_text::read_remote_messages;
use ccvcslib_run_api::reply_error;
use ccvcslib_text::run_failure;
use ccvcslib_data::{GitEnvPolicy, OperationLabel, PushReport, RefPush, VcsError};
use std::path::{Path, PathBuf};

pub fn git_push_refs(
    policy: GitEnvPolicy,
    dir: &Path,
    remote: &str,
    pushes: &[RefPush],
    label: Option<&OperationLabel>,
    atomic: bool,
) -> Result<PushReport, VcsError> {
    if pushes.is_empty() {
        return Ok(PushReport { outcomes: vec![], remote_messages: vec![] });
    }
    let label = label_env(label)?;
    let args = push_refs_args(remote, pushes, atomic)?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let env = [GIT_ENV_STORED.as_slice(), label.as_slice()].concat();
    let locks = tracking_lock_paths(policy, dir, remote, pushes)?;
    let run = || git_run_output(dir, &args, policy, &env, None, GitLimit::Unlimited);
    let output = locks_left_after(&locks, run)?;
    let outcomes = read_push_records(output.status.code(), &output.stdout, &output.stderr, pushes)
        .map_err(|error| run_failure(error, &args, &output.status))?;
    Ok(PushReport { outcomes, remote_messages: read_remote_messages(&output.stderr) })
}

/// For an armed call: one bounded `git config -z --get-regexp` of the remotes' urls and fetch refspecs (exit 1, no
/// such keys, is none; another refusal is `reply_error`'s), mapped by `push_tracking_refs` to the remote-tracking refs
/// the push moves, and their lock paths (`git_run_lock_paths`; none tracked runs no more git). Unarmed: none, no run.
fn tracking_lock_paths(policy: GitEnvPolicy, dir: &Path, remote: &str, pushes: &[RefPush]) -> Result<Vec<PathBuf>, VcsError> {
    if !CallScope::armed() {
        return Ok(Vec::new());
    }
    let args = ["config", "-z", "--get-regexp", r"^remote\..*\.(url|fetch)$"];
    let config = match git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded) {
        GitReply::Ok(bytes) => bytes,
        GitReply::Exit { status: Some(1), .. } => Vec::new(),
        other => return Err(reply_error(other)),
    };
    let remote_refs: Vec<&str> = pushes.iter().map(|push| push.remote_ref.as_str()).collect();
    git_run_lock_paths(policy, dir, false, &push_tracking_refs(&config, remote, &remote_refs), false, false)
}
