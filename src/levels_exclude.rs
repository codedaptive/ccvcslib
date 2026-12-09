//! `levels_exclude`: whether the `.gitignore` levels of a folder walk exclude one path.

use super::ignore_level::IgnoreLevel;
use super::ignore_verdict::ignore_verdict;

/// Whether `levels` exclude `rel`, a path relative to the walked folder: levels are tried from the deepest up, each
/// on the part of `rel` inside its own folder, and the first with a verdict decides; true only when that verdict is
/// Some(true).
pub(crate) fn levels_exclude(levels: &[IgnoreLevel], rel: &[u8], is_folder: bool) -> bool {
    levels
        .iter()
        .rev()
        .find_map(|(start, patterns)| ignore_verdict(patterns, &rel[*start..], is_folder))
        == Some(true)
}
