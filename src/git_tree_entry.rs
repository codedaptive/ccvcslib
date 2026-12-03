//! `git_tree_entry`: the entry at one path from the root of a tree or commit.

use super::check_full_revision_id::check_full_revision_id;
use super::git_env_stored::GIT_ENV_STORED;
use super::git_limit::GitLimit;
use super::git_read_config::GIT_READ_CONFIG;
use super::git_read_env::GIT_READ_ENV;
use super::git_run_with_input::git_run_with_input;
use super::parse_tree_entry::parse_tree_entry;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, Revision, TreeEntry, VcsError};
use std::ffi::OsStr;
use std::path::Path;

/// One `git ls-tree -z --full-tree --end-of-options <tree> -- <path>` in `dir`, non-recursive, read by
/// `parse_tree_entry`: git prints the entry at `path` itself, a folder's own record included, and nothing when
/// `tree` holds nothing there (None). A link is the link's own entry, never followed. Before git runs, `tree` must be
/// a full id (`is_full_revision_id`), else Failed("not a revision id"). The path is asked as its bytes on unix;
/// elsewhere a path that is not Unicode is Failed naming it. A path whose bytes are empty, end with `/` or hold a NUL
/// is Failed naming it: git refuses the first as an invalid pathspec, reads the second as the folder's contents
/// rather than its entry, and cannot be given the last. A leading `-` is asked as a path, since it follows `--` under
/// `GIT_LITERAL_PATHSPECS=1`. An unknown id or one naming a blob is git's own failure, Failed with its exit code and
/// words. Bounded, with `GIT_READ_CONFIG` (`-c diff.autoRefreshIndex=false`) before the subcommand,
/// `GIT_LITERAL_PATHSPECS=1` (git reads `path` as a literal name, not a pathspec pattern), `GIT_ENV_STORED` and
/// `GIT_READ_ENV`, so the tree is the stored one, never a replace ref's or a graft's.
pub(crate) fn git_tree_entry(
    policy: GitEnvPolicy,
    dir: &Path,
    tree: &Revision,
    path: &Path,
) -> Result<Option<TreeEntry>, VcsError> {
    check_full_revision_id(tree)?;
    let unusable = || VcsError::Failed(format!("not a usable tree path: {:?}", path.as_os_str()).into());
    let bytes = path_bytes(path).ok_or_else(unusable)?;
    if bytes.is_empty() || bytes.ends_with(b"/") || bytes.contains(&0) {
        return Err(unusable());
    }
    let command = [
        OsStr::new("ls-tree"),
        OsStr::new("-z"),
        OsStr::new("--full-tree"),
        OsStr::new("--end-of-options"),
        OsStr::new(&tree.0),
        OsStr::new("--"),
        path.as_os_str(),
    ];
    let args: Vec<&OsStr> = GIT_READ_CONFIG.iter().map(OsStr::new).chain(command).collect();
    let env = [GIT_ENV_STORED.as_slice(), &[("GIT_LITERAL_PATHSPECS", Some("1"))], &GIT_READ_ENV].concat();
    let reply = git_run_with_input(dir, &args, policy, &env, None, GitLimit::Bounded);
    parse_tree_entry(&reply_bytes(reply)?, bytes)
}

/// The bytes git is given for `path`: its own bytes on unix; elsewhere its UTF-8, None when it is not Unicode.
#[cfg(unix)]
fn path_bytes(path: &Path) -> Option<&[u8]> {
    Some(std::os::unix::ffi::OsStrExt::as_bytes(path.as_os_str()))
}

#[cfg(not(unix))]
fn path_bytes(path: &Path) -> Option<&[u8]> {
    path.to_str().map(str::as_bytes)
}
