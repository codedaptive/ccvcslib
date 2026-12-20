//! `WorkingCopyChanges`: the paths of a working copy that differ from its checked-out commit, by kind.

use std::path::PathBuf;

/// Three lists of paths relative to the working copy's top, each in the version-control system's order: `changed`
/// (the index or the files differ from the checked-out commit; a rename as its old and its new path), `untracked`
/// (each untracked file named, never its folder; an untracked nested repository is one entry, its folder, as git
/// lists it) and `conflicted` (paths left unmerged, in no other list). Ignored files are in none; a clean working
/// copy gives three empty lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkingCopyChanges {
    pub changed: Vec<PathBuf>,
    pub untracked: Vec<PathBuf>,
    pub conflicted: Vec<PathBuf>,
}
