//! `check_full_ref_name`: the refusal of a ref name a write may not give git, or a HEAD file may not name (question 86).

use ccvcslib_data::VcsError;

/// Ok for a name starting with `refs/` and holding no NUL, line feed or carriage return. Otherwise Failed with no exit
/// status: "not a full ref name" for a name not starting with `refs/` (which also keeps a name starting with `-` from
/// git), and "ref name holds a NUL or line break: <name>" (the name escaped) for the rest.
pub fn check_full_ref_name(name: &str) -> Result<(), VcsError> {
    if !name.starts_with("refs/") {
        return Err(VcsError::Failed("not a full ref name".into()));
    }
    if name.contains(['\0', '\n', '\r']) {
        return Err(VcsError::Failed(format!("ref name holds a NUL or line break: {name:?}").into()));
    }
    Ok(())
}
