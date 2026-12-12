//! `git_wait`: how the crate's runs (`git_run_child`, `git_run_counted`) wait for their git, stopping it with its
//! group when the call is stopped; the runs keep the slot through it and give it back themselves.
//!
//! No sibling unit tests: it waits on a running git, which a unit test may not start; its ZITs are the runs'
//! readers, `git_run`'s in `src/git_run_tests.rs`, the stopped hook runs' in `src/git_stop_tests.rs`, the commit's in
//! `tests/vcs/git_vcs_commit_writes.rs` and `listing_size`'s in `tests/vcs/git_vcs_tree_and_misc_reads.rs`.

use super::bounded_stop_notice::bounded_stop_notice;
use super::call_scope::CallScope;
use super::git_limit::GitLimit;
use super::git_limit_bounds::git_limit_bounds;
use super::git_slot::GitSlot;
use super::wait_bounded;
use super::masked_args::masked_args;
use super::wait_until_stopped::wait_until_stopped;
use super::{VcsError, VcsFailure};
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Child, ExitStatus};
use std::sync::atomic::AtomicU64;

pub(crate) fn git_wait<S: AsRef<OsStr>>(
    child: &mut Child,
    slot: &GitSlot,
    cwd: &Path,
    args: &[S],
    limit: GitLimit,
    output: &AtomicU64,
) -> Result<ExitStatus, VcsError> {
    let bounds = git_limit_bounds(limit);
    let status = match bounds {
        Some((stall, cap)) => wait_bounded(child, &slot.group, stall, cap, output),
        None => wait_until_stopped(child, &slot.group),
    };
    if let Err(VcsError::Failed(failure)) = status {
        return Err(VcsError::Failed(VcsFailure { args: masked_args(args), ..failure }));
    }
    if matches!(status, Err(VcsError::Unavailable)) && CallScope::check().is_none() {
        if let Some((stall, cap)) = bounds {
            eprintln!("{}", bounded_stop_notice(args, cwd, stall, cap));
        }
    }
    status
}
