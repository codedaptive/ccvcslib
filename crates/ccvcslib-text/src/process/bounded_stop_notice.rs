//! `bounded_stop_notice`: the line said on stderr when a bounded wait gives up on git.

use std::ffi::OsStr;
use std::path::Path;

use crate::masked_args;
use ccvcslib_data::FiredBound;

pub fn bounded_stop_notice<S: AsRef<OsStr>>(args: &[S], cwd: &Path, fired: FiredBound) -> String {
    let (reason, bound) = match fired {
        FiredBound::Stall(stall) => ("stuck", stall),
        FiredBound::Cap(cap) => ("running", cap),
    };
    format!(
        "[ccvcslib] git {} in {} was stopped: {reason} for {} s.",
        masked_args(args).join(" "),
        cwd.display(),
        bound.as_secs(),
    )
}
