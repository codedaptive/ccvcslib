//! `reply_tree_id`: a `write-tree` reply that must hold one tree id.

use super::git_reply::GitReply;
use super::is_full_revision_id::is_full_revision_id;
use super::reply_line::reply_line;
use super::{Revision, VcsError};

/// The tree id a successful `write-tree` printed: its one line (`reply_line`), which must be a full id
/// (`is_full_revision_id`), else Failed("write-tree answered no tree id: ...") naming what came back, with no exit
/// status. Any other reply is the error `reply_line` reads from it.
pub(crate) fn reply_tree_id(reply: GitReply) -> Result<Revision, VcsError> {
    let id = reply_line(reply)?;
    if !is_full_revision_id(&id) {
        return Err(VcsError::Failed(format!("write-tree answered no tree id: {id:?}").into()));
    }
    Ok(Revision(id))
}
