use ccvcslib_text::bounded_stop_notice;
use crate::BoundedWait;
use crate::CallScope;
use ccvcslib_run_api::GitLimit;
use crate::git_limit_bounds;
use crate::GitSlot;
use crate::wait_bounded;
use ccvcslib_text::masked_args;
use crate::wait_until_stopped;
use ccvcslib_data::VcsError;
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
    let status = match git_limit_bounds(limit) {
        Some((stall, cap)) => match wait_bounded(child, &slot.group, stall, cap, output) {
            BoundedWait::Ended(status) => status,
            BoundedWait::GaveUp(fired) => {
                if CallScope::check().is_none() {
                    eprintln!("{}", bounded_stop_notice(args, cwd, fired));
                }
                Err(VcsError::Unavailable)
            }
        },
        None => wait_until_stopped(child, &slot.group),
    };
    if let Err(VcsError::Failed(mut failure)) = status {
        failure.args = masked_args(args);
        return Err(VcsError::Failed(failure));
    }
    status
}
