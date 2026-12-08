//! `gitdir_first_line`: the target a `.git` pointer file's first line names, as git reads it.

use super::first_line::first_line;

/// The `first_line` of a `.git` file with exactly the prefix `gitdir: ` stripped; None when the line does not start
/// with it or nothing follows it. Unlike `gitdir_target` (the fork's parse), later lines are never read.
pub(crate) fn gitdir_first_line(bytes: &[u8]) -> Option<&str> {
    first_line(bytes)?.strip_prefix("gitdir: ").filter(|target| !target.is_empty())
}
