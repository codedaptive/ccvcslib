//! `git_commit_index`: the index committed with a given author, no signing, empty allowed, the repository's hooks
//! run or not as `CommitHooks` says.
//! Its refusals before git runs are covered by git_commit_index_tests.rs; what git records, with and without the
//! caller's identity variables set and with each `CommitHooks`, by tests/vcs/git_vcs_commit_writes.rs.

use super::exit_error_with_stdout::exit_error_with_stdout;
use super::git_limit::GitLimit;
use super::git_no_hooks::GIT_NO_HOOKS;
use super::git_revision::git_revision;
use super::git_run_output::git_run_output;
use super::{CommitHooks, GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Commits what `dir`'s index holds with `name` and `email` as author and committer and `message` as the message,
/// then answers the new commit. Refused before git runs (Failed) when `name` or `email` is empty or holds a line
/// break or NUL, or `message` holds NUL. With `hooks` Off it runs `git -c commit.gpgsign=false -c
/// core.hooksPath=<an empty path> commit -q --no-verify --allow-empty -m <message>`, so no hook runs; with On it runs
/// `git -c commit.gpgsign=false commit -q --allow-empty -m <message>`, so the repository's hooks and its
/// `core.hooksPath` apply and git runs them, a commit-msg hook's edit to the message included. Either way
/// `GIT_AUTHOR_NAME` and `GIT_COMMITTER_NAME` are set to `name`, `GIT_AUTHOR_EMAIL` and `GIT_COMMITTER_EMAIL` to
/// `email`, and `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE` removed, so the commit records exactly the identity given,
/// dated when it runs: git ranks those variables above any config (`user.*`, `author.*`, `committer.*`), and the
/// caller's own values of them never reach this run. Nothing is signed and a commit with no change is allowed. A
/// non-zero exit (a hook's refusal among them) is Failed carrying git's stdout and stderr and its exit code, except
/// exit 128 saying "not a git repository", which is NotAWorkingCopy; Unavailable when git cannot run. A write whose
/// hooks take as long as the repository's take, so the commit runs with no time limit; the read of the new commit is
/// bounded. Answers what Tao's cli asks when it records a baseline (Off) and what Wuji asks to commit with the
/// repository's checks (On).
pub(crate) fn git_commit_index(
    policy: GitEnvPolicy,
    dir: &Path,
    name: &str,
    email: &str,
    message: &str,
    hooks: CommitHooks,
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
    let args: &[&str] = match hooks {
        CommitHooks::Off => &[
            "-c", "commit.gpgsign=false", "-c", GIT_NO_HOOKS,
            "commit", "-q", "--no-verify", "--allow-empty", "-m", message,
        ],
        CommitHooks::On => &["-c", "commit.gpgsign=false", "commit", "-q", "--allow-empty", "-m", message],
    };
    let output = git_run_output(dir, args, policy, &identity, None, GitLimit::Unlimited).ok_or(VcsError::Unavailable)?;
    if !output.status.success() {
        return Err(exit_error_with_stdout(output.status.code(), &output.stdout, &output.stderr));
    }
    git_revision(policy, dir)
}
