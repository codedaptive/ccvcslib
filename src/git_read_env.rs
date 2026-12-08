//! `GIT_READ_ENV`: the per-run variable every read question's git runs with, except question 49's `remote_refs`.
//!
//! No sibling unit tests: it is a constant, and what it does is git's; its ZITs are the partial-clone tests in
//! `tests/vcs/git_vcs_stored_objects.rs` and `tests/vcs/git_vcs_file_bytes.rs`, and, for the writes,
//! `tests/vcs/git_vcs_working_copy_writes.rs`.

/// `GIT_NO_LAZY_FETCH=1`: in a partial clone git never fetches an object it lacks from the promisor remote, so an
/// absent object is answered as one with no object (the spec's section 1, rule 6). Given by every run of a read
/// question, `git_run`'s included, except question 49's `remote_refs`, which asks the network by design. No run of a
/// write question gives it, a write's own reads included: a write that checks files out may need the blobs a partial
/// clone fetches. The exceptions are question 63's `ls-tree` and `cat-file --batch-check` that find the blobs it may
/// fetch (`prefetch_missing_blobs`), which set the same variable themselves so that, on git 2.44 and later, asking
/// which are missing fetches none; and question 85, which asks question 79 whether a copy is whole, so 79's
/// `ls-files` (it reads no object) runs with it there too.
/// The usage probe (`replay -h`) that `can_replay` shares with question 56's write runs unmarked
/// too, beside `remote_refs`; it reads no object. Git before 2.44 ignores the variable, so there a read in a partial
/// clone may still fetch; reads keep no version floor (rule 6).
pub(crate) const GIT_READ_ENV: [(&str, Option<&str>); 1] = [("GIT_NO_LAZY_FETCH", Some("1"))];
