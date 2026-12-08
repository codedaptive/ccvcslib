//! `git_sparse_leaves_out`: whether a working copy's sparse patterns leave a path out (question 84); no git runs.
//!
//! No sibling unit tests: it reads the filesystem, which a unit test may not; its matcher (`parse_ignore_file`,
//! `ignore_verdict`) and path check (`sparse_query_path`) have their own; it is proved by
//! tests/vcs/git_vcs_sparse_leaves_out.rs.

use super::cannot_read::cannot_read;
use super::ignore_verdict::ignore_verdict;
use super::own_git_dir::own_git_dir;
use super::parse_ignore_file::parse_ignore_file;
use super::sparse_query_path::sparse_query_path;
use super::VcsError;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// True when `<git dir>/info/sparse-checkout` leaves `path` out. `path` is checked by `sparse_query_path` before
/// anything is read (a trailing `/` asks it as a folder). The git dir is `own_git_dir(dir)`; none is
/// Failed("no .git of its own"). No patterns file is false; one that cannot be read otherwise is Failed naming it.
/// Every pattern is relative to the top, cone or not (no configuration is read). As git's `path_in_sparse_checkout`
/// does, the nearest decided wins: `path` itself, then each folder above it, nearest first, asked as a folder; the
/// first verdict answers (a positive pattern keeps it in: false; a negated one leaves it out: true), and a path no
/// pattern decides is left out (true).
pub(crate) fn git_sparse_leaves_out(dir: &Path, path: &str) -> Result<bool, VcsError> {
    let (rest, is_folder) = sparse_query_path(path)?;
    let git_dir = own_git_dir(dir).ok_or_else(|| VcsError::Failed("no .git of its own".into()))?;
    let file = git_dir.join("info").join("sparse-checkout");
    let bytes = match fs::read(&file) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(cannot_read(&file, error)),
    };
    let patterns = parse_ignore_file(&bytes);
    let rest = rest.as_bytes();
    let folders_above = rest.iter().enumerate().rev().filter(|(_, &byte)| byte == b'/');
    let verdict = std::iter::once((rest, is_folder))
        .chain(folders_above.map(|(at, _)| (&rest[..at], true)))
        .find_map(|(candidate, as_folder)| ignore_verdict(&patterns, candidate, as_folder));
    Ok(verdict != Some(true))
}
