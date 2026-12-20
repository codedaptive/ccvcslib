//! `commit_object`: a commit's stored bytes from `git cat-file --batch`'s answer, for questions 39 and 78.

use ccvcslib_data::{Revision, VcsError};

/// `stdout` is `git cat-file --batch`'s answer for `commit`: a header line `<id> <type> <size>`, then `size` bytes of
/// the stored object, which are returned. `<id> missing` or a type other than `commit` is Failed("not a commit"), so
/// a tag or tree id is never peeled; any other answer is Failed("unexpected cat-file answer").
pub fn commit_object<'a>(stdout: &'a [u8], commit: &Revision) -> Result<&'a [u8], VcsError> {
    let unexpected = || VcsError::Failed("unexpected cat-file answer".into());
    let newline = stdout.iter().position(|&b| b == b'\n').ok_or_else(unexpected)?;
    let header = std::str::from_utf8(&stdout[..newline]).map_err(|_| unexpected())?;
    let fields: Vec<&str> = header.split(' ').collect();
    // git prints a found object's id in lowercase, whatever case it was given in.
    match fields.as_slice() {
        [id, "commit", size] if id.eq_ignore_ascii_case(&commit.0) => {
            let size: usize = size.parse().map_err(|_| unexpected())?;
            stdout[newline + 1..].get(..size).ok_or_else(unexpected)
        }
        [id, "missing"] | [id, _, _] if id.eq_ignore_ascii_case(&commit.0) => {
            Err(VcsError::Failed("not a commit".into()))
        }
        _ => Err(unexpected()),
    }
}
