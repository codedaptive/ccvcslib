//! `read_head_target`: what a HEAD file's bytes name, as question 86 reads them.

use super::check_full_ref_name::check_full_ref_name;
use super::first_line::first_line;
use super::head_target::HeadTarget;
use super::is_full_revision_id::is_full_revision_id;

/// The first line of `head` (as `first_line` reads it: up to `\n`, trailing whitespace dropped): `ref:`, any of
/// space, tab, CR or LF (git's `isspace`), then a full ref name (`is_head_ref_name`) is Ref(name); a full id
/// (`is_full_revision_id`) is Detached; anything else, an empty line or one that is not UTF-8 included, is None.
pub(crate) fn read_head_target(head: &[u8]) -> Option<HeadTarget<'_>> {
    let line = first_line(head)?;
    let Some(rest) = line.strip_prefix("ref:") else {
        return is_full_revision_id(line).then_some(HeadTarget::Detached);
    };
    let name = rest.trim_start_matches([' ', '\t', '\n', '\r']);
    is_head_ref_name(name).then_some(HeadTarget::Ref(name))
}

/// A name `check_full_ref_name` accepts with no `/`-separated part empty, `.` or `..`.
fn is_head_ref_name(name: &str) -> bool {
    check_full_ref_name(name).is_ok() && name.split('/').all(|part| !matches!(part, "" | "." | ".."))
}
