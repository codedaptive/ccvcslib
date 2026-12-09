//! `git_head_watch_paths`: the paths whose change shows a working copy's HEAD may have moved (question 86); no git
//! runs.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; its reads (`reftable_refs`,
//! `read_head_target`) have their own; `git_worktree_link` is proved by tests/vcs/git_vcs_worktree_link.rs, and it by
//! tests/vcs/git_vcs_head_watch_paths.rs.

use super::cannot_read::cannot_read;
use super::git_worktree_link::git_worktree_link;
use super::head_target::HeadTarget;
use super::read_head_target::read_head_target;
use super::reftable_refs::reftable_refs;
use super::{VcsError, WorktreeLink};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Ref names git keeps per working copy, so their loose files are in the own git dir rather than the common dir.
const PER_WORKTREE: [&str; 3] = ["refs/worktree/", "refs/bisect/", "refs/rewritten/"];

/// The own git dir and common dir from `git_worktree_link(dir)`: a Folder's are both `dir/.git`; a Linked copy's are
/// `admin` and `common`, or `admin` twice when it has no `commondir`; Absent is Failed("no .git of its own") and
/// Unknown Failed naming `dir/.git`. The common dir's `config` (none there reads as files) decides the backend by
/// `reftable_refs`. Reftable: each `reftable/tables.list`, own first, each Failed naming it when missing. Files: the
/// own `HEAD`, Failed naming it when it cannot be read or `read_head_target` reads nothing; a detached HEAD alone; for
/// a ref, its loose file (own git dir for `PER_WORKTREE` names, else the common dir) or the nearest existing folder
/// above it, the file never read, then the common dir's `packed-refs` when it exists. A path is given once, first
/// place kept; none is made canonical.
pub(crate) fn git_head_watch_paths(dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let (own, common) = match git_worktree_link(dir)? {
        WorktreeLink::Folder => (dir.join(".git"), dir.join(".git")),
        WorktreeLink::Linked { admin, common } => (admin.clone(), common.unwrap_or(admin)),
        WorktreeLink::Absent => return Err(VcsError::Failed("no .git of its own".into())),
        WorktreeLink::Unknown => {
            return Err(VcsError::Failed(format!("not a git folder or link: {}", dir.join(".git").display()).into()))
        }
    };
    let config_path = common.join("config");
    let config = match fs::read(&config_path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(cannot_read(&config_path, error)),
    };
    let paths = if reftable_refs(&config, &config_path)? {
        reftable_paths(&own, &common)?
    } else {
        files_paths(&own, &common)?
    };
    let mut once = Vec::with_capacity(paths.len());
    for path in paths {
        if !once.contains(&path) {
            once.push(path);
        }
    }
    Ok(once)
}

/// `<own>/reftable/tables.list`, then `<common>/reftable/tables.list`; Failed naming the first that cannot be read.
fn reftable_paths(own: &Path, common: &Path) -> Result<Vec<PathBuf>, VcsError> {
    [own, common]
        .into_iter()
        .map(|git_dir| {
            let list = git_dir.join("reftable").join("tables.list");
            fs::symlink_metadata(&list).map(|_| list.clone()).map_err(|error| cannot_read(&list, error))
        })
        .collect()
}

/// HEAD, then for a ref its loose file or nearest existing folder above it, then packed-refs when it exists.
fn files_paths(own: &Path, common: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let head = own.join("HEAD");
    let bytes = fs::read(&head).map_err(|error| cannot_read(&head, error))?;
    let name = match read_head_target(&bytes) {
        None => return Err(VcsError::Failed(format!("not a ref or full id: {}", head.display()).into())),
        Some(HeadTarget::Detached) => return Ok(vec![head]),
        Some(HeadTarget::Ref(name)) => name,
    };
    let base = if PER_WORKTREE.iter().any(|prefix| name.starts_with(prefix)) { own } else { common };
    let loose = base.join(name);
    let watched = loose.ancestors().find(|path| *path == base || exists(path)).unwrap_or(base).to_path_buf();
    let packed = common.join("packed-refs");
    Ok([Some(head), Some(watched), exists(&packed).then_some(packed)].into_iter().flatten().collect())
}

/// Whether something is at `path`, read from its own metadata (a link is not followed).
fn exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}
