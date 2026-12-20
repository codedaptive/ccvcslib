//! `refuse_tree_entries`: the refusal `tree_of_entries` answers for its entries before anything runs.

use super::check_full_revision_id::check_full_revision_id;
use super::refuse_tree_paths::refuse_tree_paths;
use ccvcslib_data::{RevisionEntryKind, TreeEntryAt, TreeWithPathsRefusal, VcsError};

/// Ok when every entry can be written, else the first refusal with no exit status: Failed("not a usable entry:
/// <path>: <why>"), the path written with `{:?}`, except an id's, which is `check_full_revision_id`'s bare
/// Failed("not a revision id"). Pure: nothing runs. First the paths, by `refuse_tree_paths`: the first path in the
/// order given that is empty, holds a NUL or is not as a tree stores it (a leading or trailing `/`, an empty, `.` or
/// `..` part); only when every path passes, the first pair where one path is inside another's, which is named. Then
/// each entry in order: a `Folder` kind (an index holds no folder entry), an
/// id that is not a full id, a path an earlier entry gave (`refuse_tree_paths` lets a repeat through). Any other path,
/// `-x` included, is taken as it is: it reaches git only on stdin to `update-index -z --index-info`, where git reads it
/// as a path whatever its first character.
pub fn refuse_tree_entries(entries: &[TreeEntryAt]) -> Result<(), VcsError> {
    let paths = entries.iter().map(|entry| entry.path.clone()).collect::<Vec<_>>();
    if let Some(refusal) = refuse_tree_paths(&paths) {
        return Err(match refusal {
            TreeWithPathsRefusal::Unusable { path } => refused(&path, "empty or holds a NUL"),
            TreeWithPathsRefusal::NotAsStored { path } => refused(&path, "not as a tree stores it"),
            TreeWithPathsRefusal::Overlap { folder, inner } => refused(&inner, &format!("inside {folder:?}")),
            // `refuse_tree_paths` answers only the three above; these two are `tree_with_paths`' own, after its reads.
            TreeWithPathsRefusal::FolderInFrom { path } | TreeWithPathsRefusal::FolderInBase { path } => {
                refused(&path, "a folder")
            }
        });
    }
    for (at, entry) in entries.iter().enumerate() {
        if entry.kind == RevisionEntryKind::Folder {
            return Err(refused(&entry.path, "a Folder kind"));
        }
        check_full_revision_id(&entry.id)?;
        if entries[..at].iter().any(|earlier| earlier.path == entry.path) {
            return Err(refused(&entry.path, "given twice"));
        }
    }
    Ok(())
}

fn refused(path: &str, why: &str) -> VcsError {
    VcsError::Failed(format!("not a usable entry: {path:?}: {why}").into())
}
