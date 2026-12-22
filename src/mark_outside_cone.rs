//! `mark_outside_cone`: an index's entries outside a partial copy's cone marked skip-worktree.
//! No sibling unit tests: a ZUT uses only pure code for real (rule 11), and this runs git and reads the disk, so its
//! tests are ZITs, through its callers: tests/vcs/git_vcs_tree_writes.rs (`files_as_tree_*`),
//! tests/vcs/git_vcs_working_copy_writes.rs (`set_index_*`) and the `commit_with_hooks_*` tests in
//! tests/vcs/git_vcs_commit_writes.rs.

use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_run_with_input::git_run_with_input;
use super::path_from_bytes::path_from_bytes;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::collections::HashSet;
use std::path::Path;

pub(crate) fn mark_outside_cone(
    policy: GitEnvPolicy,
    top: &Path,
    env: &[(&str, Option<&str>)],
    config: &[&str],
    limit: GitLimit,
    only_absent: bool,
) -> Result<Vec<u8>, VcsError> {
    let run = |args: &[&str], input: Option<&[u8]>, limit| {
        git_run_with_input(top, &[config, GIT_READ_CONFIG.as_slice(), args].concat(), policy, env, input, limit)
    };
    let entries = reply_bytes(run(&["ls-files", "-z"], None, limit))?;
    let inside = reply_bytes(run(&["sparse-checkout", "check-rules", "-z"], Some(&entries), limit))?;
    let inside: HashSet<&[u8]> = inside.split(|byte| *byte == 0).collect();
    let mut marked = Vec::new();
    for path in entries.split(|byte| *byte == 0).filter(|path| !path.is_empty() && !inside.contains(path)) {
        if only_absent && on_disk(&top.join(path_from_bytes(path)?))? {
            continue;
        }
        marked.extend_from_slice(path);
        marked.push(0);
    }
    if marked.is_empty() {
        return Ok(marked);
    }
    let write_limit = if limit == GitLimit::Bounded { GitLimit::BoundedWrite } else { limit };
    reply_bytes(run(&["update-index", "-z", "--skip-worktree", "--stdin"], Some(&marked), write_limit))?;
    Ok(marked)
}

/// Whether anything is at `path` on disk, read as git's own sparse code decides presence, with lstat (metadata read
/// without following a symlink): an entry of any type there counts, a file, a symlink (a dangling one too) or a
/// folder. A path whose lstat fails with NotFound is absent, and so is one failing with NotADirectory: a file stands
/// where a folder of the path would be (a local edit, or a tree that changes file `x` into folder `x` with `x/y`
/// under it), and no path under a file can be on disk. Any other failure is Failed naming the path, since marking
/// skip-worktree a path that has something on disk is the harm the caller avoids.
fn on_disk(path: &Path) -> Result<bool, VcsError> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(error) if matches!(error.kind(), NotFound | NotADirectory) => Ok(false),
        Err(error) => Err(super::cannot_read::cannot_read(path, error)),
    }
}
