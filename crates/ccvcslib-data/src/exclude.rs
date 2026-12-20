//! `Exclude`: one path `files_as_tree` leaves out while it takes the working copy's files.
//!
//! No sibling unit tests: plain data with no logic; its pathspecs and refusals are tested through `exclude_pathspec`
//! in `exclude_pathspec_tests.rs`, and what each variant leaves out through `files_as_tree_*` in
//! `tests/vcs/git_vcs_tree_writes.rs`.

/// A path left out of `files_as_tree`. Each is literal: no character in it is a pattern, `*`, `?`, `[` and `\`
/// included, and a leading `-` is taken as it is. An empty one, or one with an empty, `.` or `..` part, a leading or
/// trailing `/` or a NUL is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exclude {
    /// A folder named by one or more path parts (`target`, `node_modules`, `build/out`), at the top of the working
    /// copy and at any depth below it, with everything under it. A file of that name is not a folder and is taken.
    Folder(String),
    /// One exact path from the top of the working copy, and only that path, never the paths under a folder of that
    /// name.
    Path(String),
}
