//! `masked_args`: a git run's arguments as a failure shows them, with any URL's user part masked.

use std::ffi::OsStr;

/// Each of `args` as lossy UTF-8, in order, with the user part of every `scheme://userinfo@` in it shown as `***`:
/// after each `://`, the authority runs to the first `/`, `?` or `#` (or the end), and when it holds `@`, the text
/// before its last `@` is replaced. A password in a remote URL must not reach a caller's logs through a failure.
pub(crate) fn masked_args<S: AsRef<OsStr>>(args: &[S]) -> Vec<String> {
    args.iter().map(|arg| mask(&arg.as_ref().to_string_lossy())).collect()
}

/// `arg` with the user part of each of its URLs replaced by `***`.
fn mask(arg: &str) -> String {
    let mut masked = String::with_capacity(arg.len());
    let mut rest = arg;
    while let Some(at) = rest.find("://") {
        let (head, tail) = rest.split_at(at + 3);
        masked.push_str(head);
        let end = tail.find(['/', '?', '#']).unwrap_or(tail.len());
        rest = match tail[..end].rfind('@') {
            Some(user_end) => {
                masked.push_str("***");
                &tail[user_end..]
            }
            None => tail,
        };
    }
    masked.push_str(rest);
    masked
}
