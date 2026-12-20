//! `label_env`: the per-run variable an operation label adds to a write's git run.

use super::is_allowed_label::is_allowed_label;
use ccvcslib_data::{OperationLabel, VcsError};

/// The pair a write appends to its git run's env for `label`: None for no label (the run sets nothing and removes
/// nothing), `(name, Some(value))` for an allowed one, and Failed("label not allowed") with no exit status for any
/// other, which the write answers before git runs.
pub fn label_env(label: Option<&OperationLabel>) -> Result<Option<(&str, Option<&str>)>, VcsError> {
    match label {
        None => Ok(None),
        Some(label) if is_allowed_label(label) => Ok(Some((label.name.as_str(), Some(label.value.as_str())))),
        Some(_) => Err(VcsError::Failed("label not allowed".into())),
    }
}
