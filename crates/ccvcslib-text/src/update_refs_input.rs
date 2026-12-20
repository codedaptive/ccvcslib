//! `update_refs_input`: the stdin of `git update-ref --stdin -z` for a `move_refs` transaction.

use super::check_full_ref_name::check_full_ref_name;
use super::check_full_revision_id::check_full_revision_id;
use ccvcslib_data::{Expected, RefMove, Revision, VcsError};
use std::collections::HashSet;

/// One command per move in the `-z` form, each field ended by a NUL: `create SP <ref> NUL <new> NUL` for
/// MustNotExist, `update SP <ref> NUL <new> NUL <old> NUL` for At(old) with a new id, and `delete SP <ref> NUL <old>
/// NUL` for At(old) with none. Every refusal comes first, Failed with no exit status, so git never runs on it: a name
/// `check_full_ref_name` refuses (not starting with `refs/`, or holding a NUL or line break), a revision
/// `check_full_revision_id` refuses ("not a revision id"), a name given twice, and a delete of a ref that must not
/// exist; all name the ref but "not a full ref name" and "not a revision id".
pub fn update_refs_input(moves: &[RefMove]) -> Result<Vec<u8>, VcsError> {
    let mut seen = HashSet::new();
    let mut input = Vec::new();
    for movement in moves {
        let name = movement.name.as_str();
        check_full_ref_name(name)?;
        if !seen.insert(name) {
            return Err(VcsError::Failed(format!("ref given twice: {name}").into()));
        }
        let (word, ids) = command(movement)?;
        input.extend_from_slice(format!("{word} {name}\0").as_bytes());
        for id in ids {
            input.extend_from_slice(format!("{id}\0").as_bytes());
        }
    }
    Ok(input)
}

/// The command word and the ids after the ref name, new before old, each checked to be a full id.
fn command(movement: &RefMove) -> Result<(&'static str, Vec<&str>), VcsError> {
    match (&movement.expected, &movement.new) {
        (Expected::MustNotExist, Some(new)) => Ok(("create", vec![full_id(new)?])),
        (Expected::At(old), Some(new)) => Ok(("update", vec![full_id(new)?, full_id(old)?])),
        (Expected::At(old), None) => Ok(("delete", vec![full_id(old)?])),
        (Expected::MustNotExist, None) => {
            Err(VcsError::Failed(format!("nothing to delete: {} must not exist", movement.name).into()))
        }
    }
}

/// `revision`'s id once `check_full_revision_id` passes it.
fn full_id(revision: &Revision) -> Result<&str, VcsError> {
    check_full_revision_id(revision)?;
    Ok(&revision.0)
}
