//! `commit_tree_refusals`: the inputs a commit of a tree is refused for before any git process starts.
//! Covered by commit_tree_refusals_tests.rs.

use super::check_full_revision_id::check_full_revision_id;
use super::git_person_vars::GIT_PERSON_VARS;
use super::person_env::person_env;
use ccvcslib_data::{Person, Revision, VcsError};

/// Refuses, in this order and as Failed with no exit status: a `tree` then a parent that `check_full_revision_id`
/// refuses ("not a revision id"), an `author` then a `committer` that `person_env` refuses, and a `message` holding NUL
/// ("message contains NUL": git would store the bytes after it, which a `&str` caller cannot mean).
pub fn commit_tree_refusals(
    tree: &Revision,
    parents: &[Revision],
    message: &str,
    author: Option<&Person>,
    committer: Option<&Person>,
) -> Result<(), VcsError> {
    std::iter::once(tree).chain(parents).try_for_each(check_full_revision_id)?;
    let [author_vars, committer_vars] = GIT_PERSON_VARS;
    person_env(author_vars, author)?;
    person_env(committer_vars, committer)?;
    if message.contains('\0') {
        return Err(VcsError::Failed("message contains NUL".into()));
    }
    Ok(())
}
