//! `RevisionEntryKind`: what a `RevisionEntry` is.

/// The kind of entry a revision holds. The listings of a revision's files and of the index's tracked entries hold the
/// first four kinds only, each from git's mode by `kind_of_mode`; `Folder` is answered only by `tree_entry`
/// (question 46).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevisionEntryKind {
    /// Mode 100644: a file.
    File,
    /// Mode 100755: an executable file.
    ExecutableFile,
    /// Mode 120000: a link.
    Link,
    /// Mode 160000: a nested repository, held at a revision.
    NestedRepository,
    /// Mode 040000: a folder, a tree.
    Folder,
}
