//! `commit_tree_id`: the commit id a `git commit-tree` run answered.
//!
//! Its cases are read by commit_tree_id_tests.rs; its success and exit cases also through the ZITs
//! (tests/vcs/git_vcs_object_writes.rs, tests/vcs/git_vcs_signed_commits.rs).

use super::git_reply::GitReply;
use super::is_full_revision_id::is_full_revision_id;
use super::reply_line::reply_line;
use super::{Revision, VcsError};

/// `reply_line` of `reply`, which must be one full id, else Failed naming what came back.
pub(crate) fn commit_tree_id(reply: GitReply) -> Result<Revision, VcsError> {
    let id = reply_line(reply)?;
    if !is_full_revision_id(&id) {
        return Err(VcsError::Failed(format!("commit-tree answered no commit id: {id:?}").into()));
    }
    Ok(Revision(id))
}
