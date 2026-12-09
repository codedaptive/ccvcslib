//! `FileKindSettings`: the two settings git reads to record a file's kind, as `Vcs::file_kind_settings` answers them.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through `file_kind_settings` in
//! `tests/vcs/git_vcs_file_kind_settings.rs`.

/// The answer of question 87, `file_kind_settings`: the values git uses in a folder, as `git add` there reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileKindSettings {
    /// `core.fileMode`: when false, git ignores the executable bit: `git add` keeps the mode an indexed file has and
    /// records a new file as 100644.
    pub file_mode: bool,
    /// `core.symlinks`: when false, git checks links out as plain files holding the target, and `git add` of a plain
    /// file over an indexed link (120000) keeps 120000; when true it records 100644.
    pub symlinks: bool,
}
