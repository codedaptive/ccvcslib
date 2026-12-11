//! `ConfigSetting`: a configuration key's value with the scope and file it came from, as `Vcs::config_origin` answers
//! it.
//!
//! No sibling unit tests: it is plain data with no logic; what it carries is tested through `config_origin` in
//! `tests/vcs/git_vcs_config_origin.rs`.

use super::ConfigScope;
use std::path::PathBuf;

/// The answer of question 92, `config_origin`: the value git uses for a key in a folder, and where it is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigSetting {
    /// The value as written in the file: an empty value is `""` and a line break is kept; it is not read as a
    /// boolean, a path or anything else.
    pub value: String,
    /// The scope of the file that sets it; an included file takes the scope of the file that includes it.
    pub scope: ConfigScope,
    /// The file that sets it, always absolute; an included file is named itself.
    pub origin: PathBuf,
}
