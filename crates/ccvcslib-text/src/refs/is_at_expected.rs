//! `is_at_expected`: whether a ref read back holds the value a `RefMove` expected.

use ccvcslib_data::{Expected, Revision};

/// MustNotExist holds when the ref is absent; At(id) when it points at `id`, compared ignoring ASCII case, since git
/// prints ids in lowercase and a caller's full id may be in uppercase.
pub fn is_at_expected(expected: &Expected, current: Option<&Revision>) -> bool {
    match (expected, current) {
        (Expected::MustNotExist, current) => current.is_none(),
        (Expected::At(id), Some(current)) => id.0.eq_ignore_ascii_case(&current.0),
        (Expected::At(_), None) => false,
    }
}
