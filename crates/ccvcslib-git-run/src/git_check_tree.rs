//! `git_check_tree`: the refusal of a tree argument that is not a full id of a tree, for the working-copy writes.

use ccvcslib_text::check_full_revision_id;
use ccvcslib_text::GIT_ENV_STORED;
use ccvcslib_run_api::GitLimit;
use ccvcslib_text::GIT_READ_CONFIG;
use ccvcslib_run_api::GitReply;
use super::git_run_with_input::git_run_with_input;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// Ok when `tree` is a full id (`check_full_revision_id`, else Failed("not a revision id") before any run) that names
/// a tree in `dir`'s repository: one run, `git -c diff.autoRefreshIndex=false cat-file -t --end-of-options <tree>`,
/// with `GIT_ENV_STORED` and no time limit (a working-copy write's runs have none). Any other type is Failed("not a
/// tree id"): a commit id is refused although git takes a commit where a tree is wanted elsewhere. Git's refusal (an
/// unknown object is exit 128) is `reply_error`'s.
pub fn git_check_tree(policy: GitEnvPolicy, dir: &Path, tree: &Revision) -> Result<(), VcsError> {
    check_full_revision_id(tree)?;
    let args = [GIT_READ_CONFIG.as_slice(), &["cat-file", "-t", "--end-of-options", &tree.0]].concat();
    match git_run_with_input(dir, &args, policy, &GIT_ENV_STORED, None, GitLimit::Unlimited) {
        GitReply::Ok(out) if String::from_utf8_lossy(&out).trim() == "tree" => Ok(()),
        GitReply::Ok(_) => Err(VcsError::Failed("not a tree id".into())),
        refused => Err(reply_error(refused)),
    }
}
