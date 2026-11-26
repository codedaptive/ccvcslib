//! `git_commit_index`: the index committed with a given author, no hooks, no signing, empty allowed.
//! Its refusals before git runs are covered by git_commit_index_tests.rs; what git records by
//! tests/vcs/git_vcs_commit_writes.rs.

use super::git_revision::git_revision;
use super::git_run_unlimited::git_run_unlimited;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Commits what `dir`'s index holds with `name` and `email` as author and committer and `message` as the message,
/// then answers the new commit. Refused before git runs (Failed) when `name` or `email` is empty or holds a line
/// break or NUL, or `message` holds NUL. Runs `git -c user.name=<name> -c user.email=<email> -c
/// commit.gpgsign=false -c core.hooksPath=<an empty path> commit -q --no-verify --allow-empty -m <message>`: no hook
/// runs, nothing is signed, and a commit with no change is allowed. A git failure is Failed with git's words. A write,
/// so the commit runs with no time limit; the read of the new commit is bounded. Answers what Tao's cli asks when it
/// records a baseline (today `commit -q --allow-empty -m` with its own identity and `commit.gpgsign=false`).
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
    let (user, mail) = (format!("user.name={name}"), format!("user.email={email}"));
    let hooks = if cfg!(windows) { "core.hooksPath=NUL" } else { "core.hooksPath=/dev/null" };
    let args = [
        "-c", &user, "-c", &mail, "-c", "commit.gpgsign=false", "-c", hooks,
        "commit", "-q", "--no-verify", "--allow-empty", "-m", message,
    ];
    reply_bytes(git_run_unlimited(dir, &args, policy))?;
    git_revision(policy, dir)
}
