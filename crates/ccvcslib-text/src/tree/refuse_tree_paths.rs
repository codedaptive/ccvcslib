//! `refuse_tree_paths`: the refusal `tree_with_paths` answers for its paths, and `refuse_tree_entries` for its
//! entries' paths, before anything runs.

use ccvcslib_data::TreeWithPathsRefusal;

/// The first refusal of `paths`, None when every path can be taken. Pure: nothing runs. Each path in the order given
/// is Unusable when it is empty (git would read it as the whole tree) or holds a NUL (which ends a path in git's
/// input), then NotAsStored when it has a leading or trailing `/` or an empty, `.` or `..` part, since a tree stores
/// no such name. Only when every path passes both: Overlap for the first pair in the order given (the earlier path of
/// the pair, then the later) where one path is a folder prefix of the other (`p` and `p/...`), the shorter named
/// `folder`, since taking a folder's entry and an entry inside it would contradict each other. Any other text, `-x`,
/// `a:b` and `a*` included, is taken as it is: `tree_with_paths` reads each path after `--` with `GIT_LITERAL_PATHSPECS=1`
/// and on stdin to `update-index -z --index-info`, `tree_of_entries` on that stdin only, as a path whatever its first
/// character.
pub fn refuse_tree_paths(paths: &[String]) -> Option<TreeWithPathsRefusal> {
    for path in paths {
        if path.is_empty() || path.contains('\0') {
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
