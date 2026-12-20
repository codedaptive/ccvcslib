//! `parse_checked_out`: the branch headers of `git status --porcelain=v2 --branch -z` as what is checked out.

use super::is_revision_id::is_revision_id;
use ccvcslib_data::{CheckedOut, Revision, VcsError};

/// The NUL-ended records of `status`, from which only the `# branch.oid <value>` and `# branch.head <value>` headers
/// are read (both must be there, else Failed("no branch headers")). `branch.oid` is the commit, `(initial)` for
/// none; any other value that is not an object id is Failed. `branch.head` is the branch name git prints with
/// `refs/heads/` taken off, so it is put back: `refs/heads/<name>`; `(detached)` is no branch. When HEAD names a ref
/// outside `refs/heads/`, git prints a null string's text in place of a name: `(null)` from glibc and macOS git (seen
/// on git 2.56), `(NULL)` from Git for Windows (seen on git 2.56.1.windows.1). The full ref cannot be read, so both are
/// Failed("HEAD names no branch git status can show"). `(unknown)` gets the same answer as a parser-only guard; it
/// has not been seen from real git. A value that is empty or not UTF-8 is Failed.
pub fn parse_checked_out(status: &[u8]) -> Result<CheckedOut, VcsError> {
    let (mut oid, mut head) = (None, None);
    for record in status.split(|&byte| byte == 0) {
        if let Some(value) = record.strip_prefix(b"# branch.oid ") {
            oid = Some(value);
        } else if let Some(value) = record.strip_prefix(b"# branch.head ") {
            head = Some(value);
        }
    }
    let (Some(oid), Some(head)) = (oid, head) else {
        return Err(VcsError::Failed("no branch headers".into()));
    };
    Ok(CheckedOut { branch: branch(head)?, revision: revision(oid)? })
}

/// The full ref a `branch.head` value names, None for `(detached)`.
fn branch(head: &[u8]) -> Result<Option<String>, VcsError> {
    match std::str::from_utf8(head) {
        Ok("(detached)") => Ok(None),
        Ok("(null)" | "(NULL)" | "(unknown)") => Err(VcsError::Failed("HEAD names no branch git status can show".into())),
        Ok(name) if !name.is_empty() => Ok(Some(format!("refs/heads/{name}"))),
        _ => Err(unreadable("branch.head", head)),
    }
}

/// The commit a `branch.oid` value names, None for `(initial)`.
fn revision(oid: &[u8]) -> Result<Option<Revision>, VcsError> {
    match std::str::from_utf8(oid) {
        Ok("(initial)") => Ok(None),
        Ok(id) if is_revision_id(id) => Ok(Some(Revision(id.to_string()))),
        _ => Err(unreadable("branch.oid", oid)),
    }
}

/// Failed naming the header and its value.
fn unreadable(header: &str, value: &[u8]) -> VcsError {
    VcsError::Failed(format!("not a {header} value: {:?}", String::from_utf8_lossy(value)).into())
}
