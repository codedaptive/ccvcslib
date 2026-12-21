use ccvcslib_run_api::GitRun;
use ccvcslib_text::check_full_revision_id;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::{GitLimit, GitRequest};
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_run_api::GitReply;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

pub(crate) fn git_check_tree(run: &impl GitRun, policy: GitEnvPolicy, dir: &Path, tree: &Revision) -> Result<(), VcsError> {
    check_full_revision_id(tree)?;
    let args = [GIT_READ_CONFIG.as_slice(), &["cat-file", "-t", "--end-of-options", &tree.0]].concat();
    match run.reply(&GitRequest::new(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited))? {
        GitReply::Ok(out) if String::from_utf8_lossy(&out).trim() == "tree" => Ok(()),
        GitReply::Ok(_) => Err(VcsError::Failed("not a tree id".into())),
        refused => Err(reply_error(refused)),
    }
}
