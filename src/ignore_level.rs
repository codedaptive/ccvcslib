//! `IgnoreLevel`: the rules of one `.gitignore` in a folder walk.
//!
//! A type with no behaviour, so no sibling unit tests.

use super::ignore_pattern::IgnorePattern;

/// The rules of one `.gitignore`: where its folder's relative paths start inside a path relative to the walked
/// folder, and its patterns.
pub(crate) type IgnoreLevel = (usize, Vec<IgnorePattern>);
