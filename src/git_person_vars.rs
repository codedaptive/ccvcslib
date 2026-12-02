//! `GIT_PERSON_VARS`: the environment variable names git reads a commit's author and committer from.
//!
//! No sibling unit tests: it is a constant, and what it does is git's; its ZITs are the commit-writing tests in
//! `tests/vcs/git_vcs_object_writes.rs` and `commit_with_hooks_uses_edited_message_byte_for_byte` in
//! `tests/vcs/git_vcs_commit_writes.rs`, which passes an author and a committer.

/// The author's `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL` and `GIT_AUTHOR_DATE`, then the committer's
/// `GIT_COMMITTER_NAME`, `GIT_COMMITTER_EMAIL` and `GIT_COMMITTER_DATE`, each in the order `person_env` sets a
/// person's name, email and date.
pub(crate) const GIT_PERSON_VARS: [[&str; 3]; 2] = [
    ["GIT_AUTHOR_NAME", "GIT_AUTHOR_EMAIL", "GIT_AUTHOR_DATE"],
    ["GIT_COMMITTER_NAME", "GIT_COMMITTER_EMAIL", "GIT_COMMITTER_DATE"],
];
