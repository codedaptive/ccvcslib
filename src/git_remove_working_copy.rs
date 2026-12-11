//! `git_remove_working_copy`: question 67, removing a working copy and its folder.
//! Its answers before git runs are covered by git_remove_working_copy_tests.rs; what git removes by
//! tests/vcs/git_vcs_working_copy_writes.rs.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_run_with_input::git_run_with_input;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// Removes the working copy `copy` of `dir`'s repository and its folder. Before anything runs: `copy` made absolute
/// with `std::path::absolute` (relative to the process's current folder), so it never reaches git as an option and
/// names the folder the caller means; Failed when it cannot be (an empty path) or is not UTF-8. Then one run in
/// `dir` with no time limit and `GIT_ENV_STORED`: `worktree remove -- <copy>`, with `--force` before `--` only when
/// `even_with_changes`. A copy with changes and no `--force` is git's refusal (exit 128) with nothing removed,
/// Failed with its exit code and words; Unavailable when there is no git; Failed too when git cannot be started.
pub(crate) fn git_remove_working_copy(
    policy: GitEnvPolicy,
    dir: &Path,
    copy: &Path,
    even_with_changes: bool,
) -> Result<(), VcsError> {
    let copy = std::path::absolute(copy).map_err(|err| VcsError::Failed(format!("{}: {err}", copy.display()).into()))?;
    // git takes its arguments as text; a lossy `copy` would name a different folder than the one asked for.
    let Some(target) = copy.to_str() else {
        return Err(VcsError::Failed(format!("{} is not valid UTF-8", copy.display()).into()));
    };
    let force: &[&str] = if even_with_changes { &["--force"] } else { &[] };
    let args = [&["worktree", "remove"], force, &["--", target]].concat();
    reply_bytes(git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited)).map(drop)
}
