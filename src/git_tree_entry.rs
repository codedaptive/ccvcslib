//! `git_tree_entry`: the entry at one path from the root of a tree or commit.

use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_with_input::git_run_with_input;
use super::is_full_revision_id::is_full_revision_id;
use super::parse_tree_entry::parse_tree_entry;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, Revision, TreeEntry, VcsError};
use std::path::Path;

/// One `git ls-tree -z --full-tree --end-of-options <tree> -- <path>` in `dir`, non-recursive, read by
/// `parse_tree_entry`: git prints the entry at `path` itself, a folder's own record included, and nothing when
/// `tree` holds nothing there (None). A link is the link's own entry, never followed. Before git runs, `tree` must be
/// a full id (`is_full_revision_id`), else Failed("not a revision id"), and a `path` that is empty, starts with `-`,
/// ends with `/` or holds a NUL is Failed naming it: git would read the first as the whole tree, the third as the
/// folder's contents, and cannot be given the last. An unknown id or one naming a blob is git's own failure, Failed
/// with its exit code and words. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the
/// subcommand, `GIT_LITERAL_PATHSPECS=1` (git reads `path` as a literal name, not a pathspec pattern) and `GIT_ENV_STORED`, so
/// the tree is the stored one, never a replace ref's or a graft's.
pub(crate) fn git_tree_entry(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    path: &str,
) -> Result<Option<TreeEntry>, VcsError> {
    if !is_full_revision_id(&tree.0) {
        return Err(VcsError::Failed("not a revision id".into()));
    }
    if path.is_empty() || path.starts_with('-') || path.ends_with('/') || path.contains('\0') {
        return Err(VcsError::Failed(format!("not a usable tree path: {path:?}").into()));
    }
    let command = ["ls-tree", "-z", "--full-tree", "--end-of-options", &tree.0, "--", path];
    let args = [GIT_READ_CONFIG.as_slice(), &command].concat();
    let env = [GIT_ENV_STORED.as_slice(), &[("GIT_LITERAL_PATHSPECS", Some("1"))]].concat();
    let reply = git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded);
    parse_tree_entry(&reply_bytes(reply)?, path)
}
