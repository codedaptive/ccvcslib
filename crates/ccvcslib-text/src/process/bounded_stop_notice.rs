use std::ffi::OsStr;
use std::path::Path;

use crate::masked_args;
use ccvcslib_data::FiredBound;

pub fn bounded_stop_notice<S: AsRef<OsStr>>(args: &[S], cwd: &Path, fired: FiredBound) -> String {
    let (reason, bound, setting) = match fired {
        FiredBound::Stall(stall) => ("stuck", stall, "stuck_limit"),
        FiredBound::Cap(cap) => ("running", cap, "total_limit"),
    };
    let seconds = format!("{}.{:09}", bound.as_secs(), bound.subsec_nanos());
    format!(
        "[ccvcslib] git {} in {} was stopped: {reason} for {} s (setting: CallControl::{setting}).",
        masked_args(args).join(" "),
        cwd.display(),
        seconds.trim_end_matches('0').trim_end_matches('.'),
    )
}
