//! `reftable_refs`: whether a repository keeps its refs in reftable, read from its `config` file.

use super::extensions_value::extensions_value;
use ccvcslib_data::VcsError;
use std::path::Path;

/// Whether `extensions.refStorage` in `config` (the common dir's `config` file, read from `config_path`) names the
/// reftable backend, read as `extensions_value` reads it: unset or `files` is false, `reftable` true. The value is
/// compared exactly, as git writes it and as `repository_hash_length` compares `objectFormat`. Any other value is
/// Failed naming it; a `config` that is not UTF-8 is Failed naming `config_path`.
pub fn reftable_refs(config: &[u8], config_path: &Path) -> Result<bool, VcsError> {
    let value = extensions_value(config, "refstorage")
        .map_err(|_| VcsError::Failed(format!("not UTF-8: {}", config_path.display()).into()))?;
    match value {
        None | Some("files") => Ok(false),
        Some("reftable") => Ok(true),
        Some(other) => Err(VcsError::Failed(format!("unknown extensions.refStorage: {other}").into())),
    }
}
