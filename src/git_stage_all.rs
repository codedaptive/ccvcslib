//! `git_stage_all`: every change under a folder added to the index, ignore rules honoured.
//! It runs git and has no refusal before git runs, so it has no sibling unit tests; its integration test is
//! tests/vcs/git_vcs_commit_writes.rs.

use super::git_run_unlimited::git_run_unlimited;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git -c core.autocrlf=false add -A -- .` in `dir`: every new, changed and deleted file under `dir` is staged,
/// and a file the ignore rules exclude is left out. A git failure is Failed with git's words; git that cannot start is
/// Unavailable. A write, so it runs with no time limit. Answers what Tao's cli asks when it records a baseline
/// (today `git add -A`).
pub(crate) fn git_stage_all(policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    reply_bytes(git_run_unlimited(dir, &["-c", "core.autocrlf=false", "add", "-A", "--", "."], policy)).map(drop)
}
