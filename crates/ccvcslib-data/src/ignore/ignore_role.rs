//! `IgnoreRole`: what an ignore-rule file is to a working copy, as `Vcs::ignore_rule_files_by_role` answers it.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through
//! `ignore_rule_files_by_role` in `tests/vcs/git_vcs_ignore_rule_files_by_role.rs`.

/// The role of one file in the answer of question 81, `ignore_rule_files_by_role`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IgnoreRole {
    /// `<git dir>/info/exclude` of a linked worktree's own git dir, which question 5 names and git does not read.
    WorkingCopyExclude,
    /// `<common dir>/info/exclude`, the one git reads. For a working copy whose `.git` is a folder, the git dir is the
    /// common dir, so this is its one exclude entry.
    RepositoryExclude,
    /// `core.excludesFile`, read as question 5 reads it.
    ExcludesFile,
}
