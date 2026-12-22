//! `commit_tree_id`: the commit id a `git commit-tree` run answered.
//!
//! Its cases are read by commit_tree_id_tests.rs; its success and exit cases also through the ZITs
//! (tests/vcs/git_vcs_object_writes.rs, tests/vcs/git_vcs_signed_commits.rs).

use ccvcslib_run_api::GitReply;
use ccvcslib_text::is_full_revision_id;
use ccvcslib_run_api::reply_line;
use ccvcslib_data::{Revision, VcsError};

/// `reply_line` of `reply`, which must be one full id, else Failed naming what came back.
pub(crate) fn commit_tree_id(reply: GitReply) -> Result<Revision, VcsError> {
    let id = reply_line(reply)?;
    if !is_full_revision_id(&id) {
        return Err(VcsError::Failed(format!("commit-tree answered no commit id: {id:?}").into()));
    }
    Ok(Revision(id))
}
