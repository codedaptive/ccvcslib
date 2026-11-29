//! `refuse_tree_paths`: the refusal `tree_with_paths` answers for its paths before anything runs.

use super::is_option_like::is_option_like;
use super::TreeWithPathsRefusal;

/// The first refusal of `paths`, None when every path can be taken. Pure: nothing runs. Each path in the order given
/// is Unusable when it is empty (git would read it as the whole tree), holds a NUL (which ends a path in git's
/// input) or starts with `-` (`is_option_like`: no caller path may reach git looking like an option), then
/// NotAsStored when it has a leading or trailing `/` or an empty, `.` or `..` part, since a tree stores no such name.
/// Only when every path passes both: Overlap for the first pair in the order given (the earlier path of the pair,
/// then the later) where one path is a folder prefix of the other (`p` and `p/...`), the shorter named `folder`,
/// since taking a folder's entry and an entry inside it would contradict each other. Any other text, `a:b` and `a*` included, is a literal
/// name the runs read with `GIT_LITERAL_PATHSPECS=1`.
pub(crate) fn refuse_tree_paths(paths: &[String]) -> Option<TreeWithPathsRefusal> {
    for path in paths {
        if path.is_empty() || path.contains('\0') || is_option_like(path) {
            return Some(TreeWithPathsRefusal::Unusable { path: path.clone() });
        }
        if path.split('/').any(|part| matches!(part, "" | "." | "..")) {
            return Some(TreeWithPathsRefusal::NotAsStored { path: path.clone() });
        }
    }
    paths.iter().enumerate().find_map(|(at, first)| {
        paths[at + 1..].iter().find_map(|second| {
            let (folder, inner) = if first.len() < second.len() { (first, second) } else { (second, first) };
            let inside = inner.strip_prefix(folder.as_str()).is_some_and(|rest| rest.starts_with('/'));
            inside.then(|| TreeWithPathsRefusal::Overlap { folder: folder.clone(), inner: inner.clone() })
        })
    })
}
