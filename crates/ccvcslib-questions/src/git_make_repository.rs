//! `git_make_repository`: an empty repository made in an existing folder.
//! It runs git and has no refusal before git runs, so it has no sibling unit tests; its ZITs are
//! tests/vcs/git_vcs_runner_writes.rs and tests/global_hooks.rs.

use ccvcslib_git_run::CallScope;
use ccvcslib_text::GIT_NO_HOOKS;
use ccvcslib_git_run::git_run_lock_paths;
use ccvcslib_git_run::git_run_unlimited;
use ccvcslib_git_run::locks_left_after;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git -c core.hooksPath=<an empty path> init -q` run in `dir`, which must exist. No hook runs (`GIT_NO_HOOKS`), a
/// global reference-transaction hook included. A git failure is Failed with git's words; a `dir` that does not exist
/// or is not a folder is NotAWorkingCopy; git that cannot start is Failed. A write, so it runs with no time limit
/// (`git_run_unlimited`). Answers what Tensile's runners ask git when they make the repository of a sealed copy and of
/// a nested repository's copy.
/// Lock paths: for an armed call on a `dir` that is already a repository (it holds `.git`), whose config init
/// rewrites, the config's (`git_run_lock_paths`), named by `locks_left_after`; otherwise none and no more git. A
/// `.git` that git cannot read gives none, and init still runs on it, as it does for a call with no control.
pub fn git_make_repository(policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let locks = if CallScope::armed() && dir.join(".git").symlink_metadata().is_ok() {
        git_run_lock_paths(policy, dir, false, &[], false, true).unwrap_or_default()
    } else {
        Vec::new()
    };
    let args = ["-c", GIT_NO_HOOKS, "init", "-q"];
    reply_bytes(locks_left_after(&locks, || git_run_unlimited(dir, &args, policy))).map(drop)
}
