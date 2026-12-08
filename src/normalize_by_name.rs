//! `normalize_by_name`: a path with its `.` and `..` parts removed by name, as git resolves `gitdir:` and `commondir`.

use std::path::{Component, Path, PathBuf};

/// `path` with every `.` part removed and each `..` removing the part before it by name: no link is followed and the
/// filesystem is not touched. A `..` right after the root (or a prefix and root) is dropped, since the root has no
/// parent; a `..` with nothing before it to remove on a relative path (leading, or after other kept `..`) is kept.
/// `a/..` gives the empty path.
pub(crate) fn normalize_by_name(path: &Path) -> PathBuf {
    let mut kept: Vec<Component> = Vec::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => match kept.last() {
                Some(Component::Normal(_)) => {
                    kept.pop();
                }
                Some(Component::RootDir) => {}
                _ => kept.push(part),
            },
            _ => kept.push(part),
        }
    }
    kept.iter().collect()
}
