//! `git_stage_all`: every change under a folder added to the index, ignore rules honoured.
//! It runs git and has no refusal before git runs, so it has no sibling unit tests; its integration tests are
//! tests/vcs/git_vcs_commit_writes.rs and tests/global_hooks.rs.

use super::git_no_hooks::GIT_NO_HOOKS;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_unlimited::git_run_unlimited;
use super::locks_left_after::locks_left_after;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git -c core.autocrlf=false -c core.hooksPath=<an empty path> add -A -- .` in `dir`: every new, changed and deleted file under `dir` is staged,
/// and a file the ignore rules exclude is left out. No hook runs (`GIT_NO_HOOKS`), a global one included. A git failure is Failed with git's words; git that cannot start is
/// Unavailable. A write, so it runs with no time limit. Answers what Tao's cli asks when it records a baseline
/// (today `git add -A`).
/// Lock paths: dir's own index.lock (`git_run_lock_paths`), named by `locks_left_after` for the `add -A` run when the
/// call is stopped.
pub(crate) fn git_stage_all(policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let locks = git_run_lock_paths(policy, dir, true, &[], false, false)?;
    let args = ["-c", "core.autocrlf=false", "-c", GIT_NO_HOOKS, "add", "-A", "--", "."];
    reply_bytes(locks_left_after(&locks, || git_run_unlimited(dir, &args, policy))).map(drop)
}
