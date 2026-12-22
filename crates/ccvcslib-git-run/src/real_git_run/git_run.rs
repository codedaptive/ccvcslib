use super::RealGitRun;
use crate::{git_hook_run, git_program, locks_noted_after, CallScope};
use crate::{
    git_run_counted, git_run_lock_paths_full, git_run_no_config, git_run_object_heads, git_run_output,
    git_run_signing, git_run_with_input, run_under,
};
use ccvcslib_data::{CallControl, VcsError};
use ccvcslib_run_api::{GitLockPathsRequest, GitReply, GitRequest, GitRun};
use std::path::PathBuf;
use std::process::{ExitStatus, Output};

fn controlled<T>(control: &Option<CallControl>, call: impl FnOnce() -> Result<T, VcsError>) -> Result<T, VcsError> {
    match control {
        Some(control) => run_under(control, call),
        None => call(),
    }
}

fn env(request: &GitRequest) -> Vec<(&str, Option<&str>)> {
    request.env.iter().map(|(key, value)| (key.as_str(), value.as_deref())).collect()
}

fn text_args(request: &GitRequest) -> Result<Vec<&str>, VcsError> {
    request.args.iter()
        .map(|arg| arg.to_str().ok_or_else(|| VcsError::Failed("argument is not UTF-8".into())))
        .collect()
}

impl GitRun for RealGitRun {
    fn armed(&self) -> bool {
        CallScope::armed()
    }

    fn locks_left_after<T>(&self, locks: &[PathBuf], run: impl FnOnce() -> T) -> (T, Vec<PathBuf>) {
        locks_noted_after(locks, run)
    }

    fn program(&self) -> Result<PathBuf, VcsError> {
        git_program().ok_or(VcsError::Unavailable)
    }

    fn reply(&self, request: &GitRequest) -> Result<GitReply, VcsError> {
        controlled(&request.control, || {
            Ok(git_run_with_input(
                &request.cwd, &request.args, request.policy, &env(request), request.stdin.as_deref(), request.limit,
            ))
        })
    }

    fn output(&self, request: &GitRequest) -> Result<Output, VcsError> {
        controlled(&request.control, || {
            git_run_output(
                &request.cwd, &request.args, request.policy, &env(request), request.stdin.as_deref(), request.limit,
            )
        })
    }

    fn counted(&self, request: &GitRequest) -> Result<(ExitStatus, u64, Vec<u8>), VcsError> {
        controlled(&request.control, || {
            git_run_counted(&request.cwd, &text_args(request)?, request.policy, &env(request), request.limit)
        })
    }

    fn object_heads(&self, request: &GitRequest, max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        controlled(&request.control, || {
            git_run_object_heads(
                &request.cwd, &text_args(request)?, request.policy, &env(request), request.stdin.as_deref(),
                request.limit, max_bytes,
            )
        })
    }

    fn signing(&self, request: &GitRequest) -> Result<GitReply, VcsError> {
        controlled(&request.control, || {
            Ok(git_run_signing(
                &request.cwd, &request.args, request.policy, &env(request), request.stdin.as_deref().unwrap_or_default(),
            ))
        })
    }

    fn hook(&self, request: &GitRequest) -> Result<Output, VcsError> {
        controlled(&request.control, || {
            git_hook_run(request.policy, &request.cwd, &text_args(request)?, &env(request))
        })
    }

    fn no_config(&self, request: &GitRequest) -> Result<GitReply, VcsError> {
        controlled(&request.control, || {
            git_run_no_config(request.policy, &text_args(request)?, request.stdin.as_deref(), &env(request))
        })
    }

    fn lock_paths(&self, request: &GitLockPathsRequest) -> Result<Vec<PathBuf>, VcsError> {
        controlled(&request.control, || {
            git_run_lock_paths_full(
                request.policy, &request.dir, request.index, &request.refs,
                request.shallow, request.config, request.config_worktree,
            )
        })
    }
}
