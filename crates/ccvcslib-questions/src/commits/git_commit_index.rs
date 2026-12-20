use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use ccvcslib_run_api::{GitLimit, GitLockPathsRequest, GitReply, GitRun, reply_utf8_line};
use ccvcslib_text::{GIT_ENV_STORED, GIT_NO_HOOKS, GIT_READ_CONFIG, run_failure};
use crate::{exit_error_with_stdout, git_request, git_revision};
use std::path::Path;

pub fn git_commit_index(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    name: &str,
    email: &str,
    message: &str,
) -> Result<Revision, VcsError> {
    for (what, value) in [("name", name), ("email", email)] {
        if value.is_empty() || value.contains(['\n', '\r', '\0']) {
            return Err(VcsError::Failed(format!("author {what} is empty or holds a line break: {value:?}").into()));
        }
    }
    if message.contains('\0') {
        return Err(VcsError::Failed("message contains NUL".to_string().into()));
    }
    let identity = [
        ("GIT_AUTHOR_NAME", Some(name)),
        ("GIT_AUTHOR_EMAIL", Some(email)),
        ("GIT_AUTHOR_DATE", None),
        ("GIT_COMMITTER_NAME", Some(name)),
        ("GIT_COMMITTER_EMAIL", Some(email)),
        ("GIT_COMMITTER_DATE", None),
    ];
    let args = [
        "-c", "commit.gpgsign=false", "-c", GIT_NO_HOOKS,
        "commit", "-q", "--no-verify", "--allow-empty", "-m", message,
    ];
    let locks = run.lock_paths(&GitLockPathsRequest {
        policy,
        dir: dir.to_path_buf(),
        index: true,
        refs: head_refs(run, policy, dir)?,
        shallow: false,
        config: false,
        config_worktree: false,
        control: None,
    })?;
    let env = [GIT_ENV_STORED.as_slice(), &identity].concat();
    let request = git_request(dir, &args, policy, &env, None, GitLimit::Unlimited);
    let (output, _) = run.locks_left_after(&locks, || run.output(&request));
    let output = output?;
    if !output.status.success() {
        let error = exit_error_with_stdout(output.status.code(), &output.stdout, &output.stderr);
        return Err(run_failure(error, &args, &output.status));
    }
    git_revision(&ccvcslib_git_run::RealGitRun, policy, dir, &[])
}

fn head_refs(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path) -> Result<Vec<String>, VcsError> {
    let head = "HEAD".to_string();
    if !run.armed() {
        return Ok(vec![head]);
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["symbolic-ref", "-q", "HEAD"]].concat();
    match run.reply(&git_request(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded))? {
        GitReply::Exit { status: Some(1), .. } => Ok(vec![head]),
        reply => Ok(vec![head, reply_utf8_line(reply)?]),
    }
}
