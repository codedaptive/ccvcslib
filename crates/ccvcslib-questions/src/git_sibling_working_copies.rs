//! `git_sibling_working_copies`: every worktree of a folder's repository.

use ccvcslib_git_run::git_run;
use ccvcslib_text::parse_worktree_list;
use ccvcslib_run_api::reply_text;
use ccvcslib_data::{GitEnvPolicy, SiblingWorkingCopy, VcsError};
use std::path::Path;

/// `git worktree list --porcelain` in `dir`, read by `parse_worktree_list`: the main checkout and each linked
/// worktree in git's order, roots as printed.
pub fn git_sibling_working_copies(
    policy: GitEnvPolicy,
    dir: &Path,
) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
    reply_text(git_run(dir, &["worktree", "list", "--porcelain"], policy)).map(|output| parse_worktree_list(&output))
}
