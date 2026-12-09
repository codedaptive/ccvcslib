//! `git_wait`: how the crate's runs (`git_run_child`, `git_run_counted`) wait for their git, stopping it with its
//! group when the call is stopped; the runs keep the slot through it and give it back themselves.
//!
//! No sibling unit tests: it waits on a running git, which a unit test may not start; its ZITs are the runs'
//! readers, `git_run`'s in `src/git_run_tests.rs`, the stopped hook runs' in `src/git_stop_tests.rs`, the commit's in
//! `tests/vcs/git_vcs_commit_writes.rs` and `listing_size`'s in `tests/vcs/git_vcs_tree_and_misc_reads.rs`.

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
use std::time::Duration;

/// The exit status of `child`, the `git <args>` started in `cwd` holding `slot`. `limit` sets the wait: Bounded and
/// BoundedWrite are `wait_bounded` with `git_limit_bounds`' stall and cap (BoundedWrite's stall is `Duration::MAX`,
/// so it is never given up on for a stall), Unlimited is `wait_until_stopped`, which waits until git exits. Both stop git (`git_stop`: its group when it has
/// one, else git alone) once the call armed on this thread is stopped (`CallScope::check`). The bounds start here, after the slot or in-process place was taken, so a wait for
/// either is never counted as a stall. `slot` stays held through the wait: an unarmed run frees it when the wait
/// returns, an armed run after its readers end or its stop finishes (`git_run_joined`). A wait that fails answers
/// `stop_failed_wait`'s Failed, with no exit status and `args` as `masked_args` shows them, only after the stop is tried (`stop_git`: git's group when the
/// call is armed and git has one, git alone otherwise; git itself killed and waited for when not armed), so the
/// slot is not freed before then. Unavailable when the call is stopped, or (a bounded wait only) `wait_bounded` gives up
/// on git after a stall (Bounded only) or at its cap (git is then stopped as a failed wait's is, `stop_git`).
pub(crate) fn git_wait<S: AsRef<OsStr>>(
    child: &mut Child,
    slot: &GitSlot,
    cwd: &Path,
    args: &[S],
    limit: GitLimit,
) -> Result<ExitStatus, VcsError> {
    let bounds = git_limit_bounds(limit);
    let status = match bounds {
        Some((stall, cap)) => wait_bounded(child, &slot.group, stall, cap),
        None => wait_until_stopped(child, &slot.group),
    };
    if let Err(VcsError::Failed(failure)) = status {
        return Err(VcsError::Failed(VcsFailure { args: masked_args(args), ..failure }));
    }
    if matches!(status, Err(VcsError::Unavailable)) && CallScope::check().is_none() {
        // Said on stderr, labelled with this crate, since the caller only sees Unavailable. Only a bounded wait gives
        // up on git; a stopped call answers Unavailable at this level, which `GitVcsUnder::run` turns into Stopped, and
        // a failed wait said so in `stop_failed_wait`. A BoundedWrite wait (stall `Duration::MAX`) is only ever given
        // up on at its cap, so only the cap is said.
        if let Some((stall, cap)) = bounds {
            let args = args.iter().map(|arg| arg.as_ref().to_string_lossy()).collect::<Vec<_>>().join(" ");
            let cwd = cwd.display();
            let cap = cap.as_secs();
            if stall == Duration::MAX {
                eprintln!("[ccvcslib] git {args} in {cwd} was stopped: running for {cap} s.");
            } else {
                eprintln!("[ccvcslib] git {args} in {cwd} was stopped: stuck for {} s or running for {cap} s.", stall.as_secs());
            }
        }
    }
    status
}
