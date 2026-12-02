//! `git_wait`: how the crate's runs (`git_run_child`, `git_run_counted`) wait for their git, then give back its slot
//! (a hook run, `git_hook_run`, holds none).
//!
//! No sibling unit tests: it waits on a running git, which a unit test may not start; its ZITs are the runs'
//! readers, `git_run`'s in `src/git_run_tests.rs`, the commit's in `tests/vcs/git_vcs_commit_writes.rs` and
//! `listing_size`'s in `tests/vcs/git_vcs_tree_and_misc_reads.rs`.

use super::git_limit::GitLimit;
use super::git_limit_bounds::git_limit_bounds;
use super::git_slot::GitSlot;
use super::wait_bounded;
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Child, ExitStatus};

/// The exit status of `child`, the `git <args>` started in `cwd` holding `slot`. `limit` sets the wait: Bounded is
/// `wait_bounded` with `git_limit_bounds`' stall and cap, Unlimited waits until git exits. The bounds start here, after
/// the slot was taken, so a wait for a slot is never counted as a stall. `slot` is dropped as soon as the wait returns:
/// git has exited, been killed, or the wait itself failed (a failed unlimited wait may leave git running). None when the wait fails or
/// (Bounded only) `wait_bounded` gives up on git (it is then killed).
pub(crate) fn git_wait<S: AsRef<OsStr>>(
    child: &mut Child,
    slot: GitSlot,
    cwd: &Path,
    args: &[S],
    limit: GitLimit,
) -> Option<ExitStatus> {
    let bounds = git_limit_bounds(limit);
    let status = match bounds {
        Some((stall, cap)) => wait_bounded(child, stall, cap),
        None => child.wait().ok(),
    };
    drop(slot);
    if status.is_none() {
        // Said on stderr, labelled with this crate, since the caller only sees None. Only a bounded wait stops git;
        // a failed unlimited wait has nothing to name.
        if let Some((stall, cap)) = bounds {
            eprintln!(
                "[ccvcslib] git {} in {} was stopped: stuck for {} s or running for {} s.",
                args.iter().map(|arg| arg.as_ref().to_string_lossy()).collect::<Vec<_>>().join(" "),
                cwd.display(),
                stall.as_secs(),
                cap.as_secs()
            );
        }
    }
    status
}
