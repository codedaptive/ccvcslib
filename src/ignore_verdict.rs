//! `ignore_verdict`: what one folder's ignore patterns say of one path.

use super::glob_matches::glob_matches;
use super::ignore_pattern::IgnorePattern;

/// What `patterns` say of `path`: Some(true) when the last pattern that matches it is a plain one (ignored),
/// Some(false) when it is a `!` one (re-included), None when none matches. `path` is `/`-separated, relative to the
/// folder the patterns belong to, with no leading or trailing `/`. A pattern matches when it is not folder-only or
/// `is_folder` holds, and its glob matches the whole `path` when anchored, else `path`'s last part. One level only:
/// the patterns of folders above, and the rule that a path under an excluded folder stays excluded whatever a later
/// `!` says, are the caller's to apply.
pub(crate) fn ignore_verdict(patterns: &[IgnorePattern], path: &[u8], is_folder: bool) -> Option<bool> {
    let name = path.iter().rposition(|&b| b == b'/').map_or(path, |slash| &path[slash + 1..]);
    patterns
        .iter()
        .rev()
        .find(|pattern| {
            (!pattern.folder_only || is_folder) && glob_matches(&pattern.glob, if pattern.anchored { path } else { name })
        })
        .map(|pattern| !pattern.negated)
}
