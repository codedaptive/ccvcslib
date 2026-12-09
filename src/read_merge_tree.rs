//! `read_merge_tree`: the exit and output of `git merge-tree --write-tree -z --name-only` read as a `MergeOutcome`.

use super::git_reply::GitReply;
use super::is_full_revision_id::is_full_revision_id;
use super::reply_error::reply_error;
use super::{MergeOutcome, Revision, VcsError};

/// Reads git's exit `status`, `stdout` and `stderr`. Stdout starts with the merged tree's full id as a NUL-ended
/// field. Exit 0 with that tree is Clean. Exit 1 with it is Conflicted, naming each NUL-ended path after the tree up to
/// the first empty field (git's informational messages follow that field and are not read); a conflict naming no path,
/// a path that is not UTF-8, or a last path with no closing NUL is Failed. Exit 0 without a tree is Failed naming what came back, with no exit status;
/// any other exit, or exit 1 without a tree, is git's failure (`reply_error` of the exit and `stderr`).
pub(crate) fn read_merge_tree(status: Option<i32>, stdout: &[u8], stderr: &[u8]) -> Result<MergeOutcome, VcsError> {
    match (status, tree_field(stdout)) {
        (Some(0), Some((tree, _))) => Ok(MergeOutcome::Clean { tree }),
        (Some(1), Some((tree, rest))) => Ok(MergeOutcome::Conflicted { tree, paths: conflicted_paths(rest)? }),
        (Some(0), None) => Err(VcsError::Failed(
            format!("merge-tree answered no tree id: {:?}", String::from_utf8_lossy(stdout)).into(),
        )),
        _ => {
            let stderr = String::from_utf8_lossy(stderr).into_owned();
            Err(reply_error(GitReply::Exit { status, stderr, args: Vec::new(), signal: None }))
        }
    }
}

/// The tree id of `stdout`'s first NUL-ended field when it is a full id, and the bytes after that NUL.
fn tree_field(stdout: &[u8]) -> Option<(Revision, &[u8])> {
    let end = stdout.iter().position(|&byte| byte == 0)?;
    let id = std::str::from_utf8(&stdout[..end]).ok().filter(|id| is_full_revision_id(id))?;
    Some((Revision(id.to_string()), &stdout[end + 1..]))
}

/// The NUL-ended paths at the start of `rest`, up to the first empty field or the end; at least one. Bytes left with
/// no closing NUL are a cut-off answer (git's `-z` ends every name with NUL): Failed naming them.
fn conflicted_paths(mut rest: &[u8]) -> Result<Vec<String>, VcsError> {
    let mut paths = Vec::new();
    while let Some(end) = rest.iter().position(|&byte| byte == 0).filter(|&end| end > 0) {
        let path = std::str::from_utf8(&rest[..end]).map_err(|_| {
            VcsError::Failed(
                format!("merge-tree named a path that is not UTF-8: {:?}", String::from_utf8_lossy(&rest[..end])).into(),
            )
        })?;
        paths.push(path.to_string());
        rest = &rest[end + 1..];
    }
    if rest.first().is_some_and(|&byte| byte != 0) {
        return Err(VcsError::Failed(
            format!("merge-tree answer ends in a path with no NUL: {:?}", String::from_utf8_lossy(rest)).into(),
        ));
    }
    if paths.is_empty() {
        return Err(VcsError::Failed("merge-tree answered a conflict naming no path".into()));
    }
    Ok(paths)
}
