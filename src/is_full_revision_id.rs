//! `is_full_revision_id`: whether a string is a full git object id and nothing else.

/// Exactly 40 (SHA-1) or 64 (SHA-256) ASCII hex digits. Questions 39 to 46 and 51 check every revision argument with
/// it before git runs, so none can reach git as an option, an abbreviation or a revision expression.
/// `refuse_tree_entries` (question 77) checks each entry's id with it too, and `read_head_target` (question 86) a detached HEAD.
pub(crate) fn is_full_revision_id(s: &str) -> bool {
    matches!(s.len(), 40 | 64) && s.bytes().all(|c| c.is_ascii_hexdigit())
}
