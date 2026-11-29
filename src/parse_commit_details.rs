//! `parse_commit_details`: one commit read from `git cat-file --batch`'s answer for it and `git log`'s split of it.

use super::is_full_revision_id::is_full_revision_id;
use super::{CommitDetails, Person, Revision, VcsError};

/// `batch` is `git cat-file --batch`'s answer for `commit`: a header line `<id> <type> <size>`, then `size` bytes of
/// the stored object. `<id> missing` or a type other than `commit` is Failed("not a commit"), so a tag or tree id is
/// never peeled. The object's headers run to its first blank line, or to its end when it ends in a newline and has
/// no blank line; headers not ending in a newline are Failed. The first `tree`, every `parent` in order, an `author`,
/// a `committer` and the first `encoding` are noted; continuation lines (starting with a space) are skipped.
/// A missing tree, author or committer, or a malformed tree or parent line, is Failed before `read_log` is called.
/// `read_log` then runs once and answers `%an %ae %ad %cn %ce %cd`, a line each, an empty line and `%B`: the persons
/// as git splits them. Headers running to the end give an empty message, whatever the encoding. Otherwise the
/// message is every stored byte after the blank line, unless the `encoding` header names an
/// encoding other than UTF-8 (`utf-8` or `utf8`, any case, is UTF-8, as git reads it): then it is git's log body,
/// re-encoded to UTF-8 where git knows the encoding, and a stored message holding a NUL is Failed before `read_log`
/// (the log body would stop at it). A field or message not UTF-8 is Failed.
pub(crate) fn parse_commit_details(
    batch: &[u8],
    commit: &Revision,
    read_log: impl FnOnce() -> Result<Vec<u8>, VcsError>,
) -> Result<CommitDetails, VcsError> {
    let object = commit_object(batch, commit)?;
    let (head, stored) = split_object(object)?;
    let (tree, parents, reencoded) = headers(head)?;
    if reencoded && stored.is_some_and(|stored| stored.contains(&0)) {
        return Err(VcsError::Failed("commit message holds a NUL byte".into()));
    }
    let log = read_log()?;
    let (author, committer, body) = log_persons(&log)?;
    let message = match stored {
        None => String::new(),
        Some(stored) => String::from_utf8(if reencoded { body } else { stored }.to_vec())
            .map_err(|_| VcsError::Failed("commit message is not UTF-8".into()))?,
    };
    Ok(CommitDetails { tree, parents, author, committer, message })
}

/// The headers and the stored message after their blank line; no message when the headers, newline-terminated, run
/// to the end (git's log body there is not the message). Failed when they do not end in a newline.
fn split_object(object: &[u8]) -> Result<(&[u8], Option<&[u8]>), VcsError> {
    match find(object, b"\n\n") {
        Some(blank) => Ok((&object[..blank], Some(&object[blank + 2..]))),
        None => object
            .strip_suffix(b"\n")
            .map(|head| (head, None))
            .ok_or_else(|| VcsError::Failed("commit header is not terminated".into())),
    }
}

/// The tree and parents from the headers, and whether git re-encodes the message: an `encoding` header naming an
/// encoding other than UTF-8. Failed for a missing tree, author or committer, or a malformed tree or parent line.
fn headers(head: &[u8]) -> Result<(Revision, Vec<Revision>, bool), VcsError> {
    let (mut tree, mut parents, mut author, mut committer, mut encoding) = (None, Vec::new(), false, false, None);
    for line in head.split(|&b| b == b'\n') {
        match header_field(line) {
            (b"tree", value) if tree.is_none() => tree = Some(object_id(value, "tree")?),
            (b"parent", value) => parents.push(object_id(value, "parent")?),
            (b"encoding", value) if encoding.is_none() => encoding = Some(value),
            (key, _) => {
                author |= key == b"author";
                committer |= key == b"committer";
            }
        }
    }
    let tree = tree.ok_or_else(|| VcsError::Failed("commit has no tree".into()))?;
    if !author {
        return Err(VcsError::Failed("commit has no author".into()));
    }
    if !committer {
        return Err(VcsError::Failed("commit has no committer".into()));
    }
    let utf8 = |name: &[u8]| name.eq_ignore_ascii_case(b"utf-8") || name.eq_ignore_ascii_case(b"utf8");
    Ok((tree, parents, encoding.is_some_and(|name| !utf8(name))))
}

/// The log answer's six person lines, its empty seventh line, and the body after it.
fn log_persons(log: &[u8]) -> Result<(Person, Person, &[u8]), VcsError> {
    let lines: Vec<&[u8]> = log.splitn(8, |&b| b == b'\n').collect();
    let [an, ae, ad, cn, ce, cd, empty, body] = *lines.as_slice() else {
        return Err(VcsError::Failed("unexpected log answer".into()));
    };
    if !empty.is_empty() {
        return Err(VcsError::Failed("unexpected log answer".into()));
    }
    Ok((person([an, ae, ad], "author")?, person([cn, ce, cd], "committer")?, body))
}

/// A person from its name, email and date as git split them.
fn person([name, email, date]: [&[u8]; 3], role: &str) -> Result<Person, VcsError> {
    let text = |bytes: &[u8]| {
        String::from_utf8(bytes.to_vec()).map_err(|_| VcsError::Failed(format!("{role} is not UTF-8").into()))
    };
    Ok(Person { name: text(name)?, email: text(email)?, date: text(date)? })
}

/// The `size` bytes after the batch header line, when the header names `commit` as a commit.
fn commit_object<'a>(stdout: &'a [u8], commit: &Revision) -> Result<&'a [u8], VcsError> {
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

/// A header line split at its first space into key and value; a continuation line's key is empty.
fn header_field(line: &[u8]) -> (&[u8], &[u8]) {
    match line.iter().position(|&b| b == b' ') {
        Some(space) => (&line[..space], &line[space + 1..]),
        None => (line, &[]),
    }
}

/// A `tree` or `parent` value, which must be a full object id.
fn object_id(value: &[u8], field: &str) -> Result<Revision, VcsError> {
    match std::str::from_utf8(value) {
        Ok(id) if is_full_revision_id(id) => Ok(Revision(id.to_string())),
        _ => Err(VcsError::Failed(format!("malformed {field} line").into())),
    }
}

/// Where `needle` first starts in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}
