//! `IgnoreRuleFile`: one ignore-rule file of a working copy with its role, as `Vcs::ignore_rule_files_by_role`
//! answers it.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through
//! `ignore_rule_files_by_role` in `tests/vcs/git_vcs_ignore_rule_files_by_role.rs`.

use super::IgnoreRole;
use std::path::PathBuf;

/// One entry of the answer of question 81, `ignore_rule_files_by_role`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgnoreRuleFile {
    /// Where the file is, whether or not it exists.
    pub path: PathBuf,
    /// What the file is to the working copy.
    pub role: IgnoreRole,
}
