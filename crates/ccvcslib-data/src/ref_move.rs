//! `RefMove`: one ref of a `move_refs` transaction.

use super::{Expected, Revision};

/// Move the full ref `name` from `expected` to `new`; `new: None` deletes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefMove {
    pub name: String,
    pub expected: Expected,
    pub new: Option<Revision>,
}
