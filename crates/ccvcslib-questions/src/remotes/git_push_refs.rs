use ccvcslib_run_api::GitLockPathsRequest;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitRun;
use ccvcslib_run_api::GitLimit;
use ccvcslib_run_api::GitReply;
use ccvcslib_text::label_env;
use ccvcslib_text::push_tracking_refs;
use ccvcslib_text::push_refs_args;
use crate::read_push_records;
use ccvcslib_text::read_remote_messages;
use ccvcslib_run_api::reply_error;
use ccvcslib_text::run_failure;
use ccvcslib_data::{GitEnvPolicy, OperationLabel, PushReport, RefPush, VcsError};
use std::path::{Path, PathBuf};

pub fn git_push_refs(
    run: &impl GitRun,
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
    let locks = tracking_lock_paths(run, policy, dir, remote, pushes)?;
    let req = crate::git_request(
        dir, &args, policy, &[GIT_ENV_STORED.as_slice(), label.as_slice()].concat(), None, GitLimit::Unlimited,
    );
    let (output, _) = run.locks_left_after(&locks, || run.output(&req));
    let output = output?;
    let outcomes = read_push_records(output.status.code(), &output.stdout, &output.stderr, pushes)
        .map_err(|error| run_failure(error, &args, &output.status))?;
    Ok(PushReport { outcomes, remote_messages: read_remote_messages(&output.stderr) })
}

fn tracking_lock_paths(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    remote: &str,
    pushes: &[RefPush],
) -> Result<Vec<PathBuf>, VcsError> {
    if !run.armed() {
        return Ok(Vec::new());
    }
    let args = ["config", "-z", "--get-regexp", r"^remote\..*\.(url|fetch)$"];
    let config = match run.reply(&crate::git_request(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))? {
        GitReply::Ok(bytes) => bytes,
        GitReply::Exit { status: Some(1), .. } => Vec::new(),
        other => return Err(reply_error(other)),
    };
    let remote_refs: Vec<&str> = pushes.iter().map(|push| push.remote_ref.as_str()).collect();
    run.lock_paths(&GitLockPathsRequest {
        policy,
        dir: dir.to_path_buf(),
        index: false,
        refs: push_tracking_refs(&config, remote, &remote_refs),
        shallow: false,
        config: false,
        config_worktree: false,
        control: None,
    })
}
