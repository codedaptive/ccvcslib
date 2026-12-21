use crate::read_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_text::is_revision_id;
use ccvcslib_text::parse_tree_listing;
use ccvcslib_run_api::reply_bytes;
use ccvcslib_data::{GitEnvPolicy, Revision, RevisionEntry, VcsError};
use std::path::Path;

/// Lists the full revision tree and stored sizes in one `git ls-tree -r -l -z --full-tree` run.
pub fn git_files_at_revision(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    revision: &Revision,
) -> Result<Vec<RevisionEntry>, VcsError> {
    if !is_revision_id(&revision.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    let args = ["ls-tree", "-r", "-l", "-z", "--full-tree", &revision.0];
    parse_tree_listing(&reply_bytes(run.reply(&read_request(dir, &args, policy))?)?)
}
