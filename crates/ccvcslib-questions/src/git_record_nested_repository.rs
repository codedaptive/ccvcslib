//! `git_record_nested_repository`: a nested repository pinned in the index at one revision, without its folder.

use ccvcslib_git_run::git_run_lock_paths;
use ccvcslib_git_run::git_run_unlimited;
use ccvcslib_text::is_revision_id;
use ccvcslib_git_run::locks_left_after;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Refuses, before git runs, a revision that is not an object id (`is_revision_id`) and an empty `path`. Then
/// `git -c core.autocrlf=false update-index --add --cacheinfo 160000,<revision>,<path>` in `dir`: a gitlink at
/// `path` (relative to `dir`) in the index, whether or not a folder is there. `path` travels inside the one
/// `--cacheinfo` argument, so it never reaches git as an option. A git failure is Failed with git's words.
/// It writes the index, so it runs with no time limit (`git_run_unlimited`). Answers what Tensile's runners ask git
/// when they pin a nested repository in a sealed copy's index.
/// Lock paths: dir's own index.lock (`git_run_lock_paths`), named by `locks_left_after` for the update-index when the
/// call is stopped.
pub fn git_record_nested_repository(
    policy: GitEnvPolicy,
    dir: &Path,
    path: &str,
    revision: &Revision,
) -> Result<(), VcsError> {
    if !is_revision_id(&revision.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    if path.is_empty() {
        return Err(VcsError::Failed("empty nested repository path".into()));
    }
    let locks = git_run_lock_paths(policy, dir, true, &[], false, false)?;
    let cacheinfo = format!("160000,{},{path}", revision.0);
    let args = ["-c", "core.autocrlf=false", "update-index", "--add", "--cacheinfo", &cacheinfo];
    reply_bytes(locks_left_after(&locks, || git_run_unlimited(dir, &args, policy))).map(drop)
}
