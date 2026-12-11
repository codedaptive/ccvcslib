//! `git_commit_index`: the index committed with a given author, no signing, empty allowed, no hook run.
//! Its refusals before git runs are covered by git_commit_index_tests.rs; what git records, with and without the
//! caller's identity variables set, by tests/vcs/git_vcs_commit_writes.rs.

use super::call_scope::CallScope;
use super::exit_error_with_stdout::exit_error_with_stdout;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_no_hooks::GIT_NO_HOOKS;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_reply::GitReply;
use super::git_revision::git_revision;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_output::git_run_output;
use super::git_run_with_input::git_run_with_input;
use super::locks_left_after::locks_left_after;
use super::reply_utf8_line::reply_utf8_line;
use super::run_failure::run_failure;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Commits what `dir`'s index holds with `name` and `email` as author and committer and `message` as the message,
/// then answers the new commit. Refused before git runs (Failed) when `name` or `email` is empty or holds a line
/// break or NUL, or `message` holds NUL. Runs `git -c commit.gpgsign=false -c core.hooksPath=<an empty path> commit
/// -q --no-verify --allow-empty -m <message>`, so no hook runs, a hooks path the repository or the user's config sets
/// included; a commit with the repository's hooks is `git_commit_with_hooks`. `GIT_AUTHOR_NAME` and
/// `GIT_COMMITTER_NAME` are set to `name`, `GIT_AUTHOR_EMAIL` and `GIT_COMMITTER_EMAIL` to `email`, and
/// `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE` removed, so the commit records exactly the identity given, dated when it
/// runs: git ranks those variables above any config (`user.*`, `author.*`, `committer.*`), and the caller's own values
/// of them never reach this run. Nothing is signed and a commit with no change is allowed. A non-zero exit is Failed
/// carrying git's stdout and stderr (masked by `VcsFailure::new`), its exit code, its args and the signal that ended
/// it, except exit 128 saying "not a git repository", which is NotAWorkingCopy; Unavailable when there is no git,
/// Failed when git cannot be started or when its wait failed (git is then stopped). A write of the repository's index
/// and refs, so the commit runs with no time limit, with `GIT_ENV_STORED` beside the identity; the
/// read of the new commit is bounded and, being the write's own, sets no `GIT_READ_ENV`. Answers what Tao's cli asks
/// when it records a baseline.
/// Lock paths: the index's, HEAD's, the checked-out branch's and packed-refs' (`git_run_lock_paths`), named by
/// `locks_left_after`; the branch is read (`git symbolic-ref -q HEAD`, bounded, `GIT_READ_CONFIG` before it and
/// `GIT_ENV_STORED` alone, so no `GIT_READ_ENV`) only for an armed call, so an unarmed one runs no more git.
pub(crate) fn git_commit_index(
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
    let locks = git_run_lock_paths(policy, dir, true, &head_refs(policy, dir)?, false, false)?;
    let env = [GIT_ENV_STORED.as_slice(), &identity].concat();
    let run = || git_run_output(dir, &args, policy, &env, None, GitLimit::Unlimited);
    let output = locks_left_after(&locks, run)?;
    if !output.status.success() {
        let error = exit_error_with_stdout(output.status.code(), &output.stdout, &output.stderr);
        return Err(run_failure(error, &args, &output.status));
    }
    git_revision(policy, dir, &[])
}

/// HEAD, then the branch HEAD names when the call is armed and HEAD names one; HEAD alone for an unarmed call. The
/// branch is `git symbolic-ref -q HEAD`'s line (`reply_utf8_line`), run with `GIT_READ_CONFIG` before the subcommand
/// and `GIT_ENV_STORED`; its exit 1, a detached HEAD, names none, and any other refusal is `reply_utf8_line`'s error.
fn head_refs(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<String>, VcsError> {
    let head = "HEAD".to_string();
    if !CallScope::armed() {
        return Ok(vec![head]);
    }
    let args = [GIT_READ_CONFIG.as_slice(), &["symbolic-ref", "-q", "HEAD"]].concat();
    match git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Bounded) {
        GitReply::Exit { status: Some(1), .. } => Ok(vec![head]),
        reply => Ok(vec![head, reply_utf8_line(reply)?]),
    }
}
