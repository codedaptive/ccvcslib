//! `masked_args`: a git run's arguments as a failure shows them, with any URL's user part masked.

use std::ffi::OsStr;

use ccvcslib_data::masked_urls;

/// Each of `args` as lossy UTF-8, in order, masked as `masked_urls` says, as `VcsFailure::new` masks the message; a
/// password holding '://' is masked only after its last '://'.
pub fn masked_args<S: AsRef<OsStr>>(args: &[S]) -> Vec<String> {
    args.iter().map(|arg| masked_urls(&arg.as_ref().to_string_lossy())).collect()
}
