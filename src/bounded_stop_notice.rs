//! `bounded_stop_notice`: the line said on stderr when a bounded wait gives up on git.

use std::ffi::OsStr;
use std::path::Path;
use std::time::Duration;

use super::masked_args::masked_args;

/// The notice for `git <args>` in `cwd`, given up on by a bounded wait with `stall` and `cap`: the caller only sees
/// Unavailable, so the crate says on stderr which git it gave up on, labelled `[ccvcslib]`. The args are shown as
/// `masked_args` gives them, joined by spaces, so a URL's user part is masked as in a failure's args. A stall of
/// `Duration::MAX` (BoundedWrite) is never given up on for a stall, so only the cap is said: `running for <cap> s.`;
/// otherwise `stuck for <stall> s or running for <cap> s.`. No trailing newline.
pub(crate) fn bounded_stop_notice<S: AsRef<OsStr>>(args: &[S], cwd: &Path, stall: Duration, cap: Duration) -> String {
    let args = masked_args(args).join(" ");
    let cwd = cwd.display();
    let cap = cap.as_secs();
    if stall == Duration::MAX {
        return format!("[ccvcslib] git {args} in {cwd} was stopped: running for {cap} s.");
    }
    format!("[ccvcslib] git {args} in {cwd} was stopped: stuck for {} s or running for {cap} s.", stall.as_secs())
}
