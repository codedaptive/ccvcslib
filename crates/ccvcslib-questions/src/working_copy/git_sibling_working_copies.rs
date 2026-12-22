use crate::read_request;
use ccvcslib_run_api::GitRun;
use ccvcslib_text::parse_worktree_list;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, SiblingWorkingCopy, VcsError};
use std::path::Path;

/// `git worktree list --porcelain` in `dir`, read by `parse_worktree_list`: the main checkout and each linked
/// worktree in git's order, roots as printed.
pub fn git_sibling_working_copies(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
    reply_text(run.reply(&read_request(dir, &["worktree", "list", "--porcelain"], policy))?).map(|output| parse_worktree_list(&output))
}
