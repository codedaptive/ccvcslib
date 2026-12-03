//! `git_pack_store`: question 70, packing the repository's store with git's gc maintenance.
//!
//! No sibling unit tests: it only runs git, refusing nothing before; its ZITs are `pack_store_*` in
//! `tests/vcs/git_vcs_remote_writes.rs`.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_reply::GitReply;
use super::git_run_lock_paths::git_run_lock_paths;
use super::git_run_with_input::git_run_with_input;
use super::locks_left_after::locks_left_after;
use super::reply_error::reply_error;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git maintenance run --task=gc` in `dir`: runs the gc task now, whatever the store holds (the auto thresholds
/// apply only with `--auto`, which is not given), with `GIT_ENV_STORED` and no time limit (`GitLimit::Unlimited`, spec 5.3): packing takes as long as the store needs.
/// Exit 0 is Ok, including when another maintenance run holds its lock, where git skips quietly (spec
/// 70); any other reply is `reply_error`'s.
/// Lock paths: `<common>/packed-refs.lock`, which the gc task's `pack-refs --all --prune` takes to write packed-refs,
/// named by `locks_left_after` around the run. The loose ref locks taken while pruning and the reflog locks are not
/// named: they are not of refs it moves or creates.
pub(crate) fn git_pack_store(policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    let args = ["maintenance", "run", "--task=gc"];
    // Asked for the ref `packed-refs`, `git_run_lock_paths` gives `<common>/packed-refs.lock` as both that ref's lock
    // and the packed-refs lock every ref adds, once: the one lock this run writes a ref through.
    let locks = git_run_lock_paths(policy, dir, false, &["packed-refs".to_string()], false, false)?;
    let run = || git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited);
    match locks_left_after(&locks, run) {
        GitReply::Ok(_) => Ok(()),
        reply => Err(reply_error(reply)),
    }
}
