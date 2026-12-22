use ccvcslib_run_api::GitReply;
use ccvcslib_text::is_full_revision_id;
use ccvcslib_run_api::reply_line;
use ccvcslib_data::{Revision, VcsError};

pub(crate) fn reply_tree_id(reply: GitReply) -> Result<Revision, VcsError> {
    let id = reply_line(reply)?;
    if !is_full_revision_id(&id) {
        return Err(VcsError::Failed(format!("write-tree answered no tree id: {id:?}").into()));
    }
    Ok(Revision(id))
}
