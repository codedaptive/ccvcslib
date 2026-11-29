//! `parse_commit_details`: one commit read from `git cat-file --batch`'s answer for it.

use super::is_full_revision_id::is_full_revision_id;
use super::{CommitDetails, Person, Revision, VcsError};

/// `stdout` of `git cat-file --batch` given `commit`'s id: a header line `<id> <type> <size>`, then `size` bytes of
/// the stored object. `<id> missing` or a type other than `commit` is Failed("not a commit"), so a tag or tree id is
/// never peeled to a commit. The object's headers run to its first blank line: the first `tree`, every `parent` in
/// order, the first `author` and `committer`; any other header (encoding, gpgsig, mergetag) and every continuation
/// line (starting with a space) is skipped. The message is every byte after that blank line, exactly. A missing
/// tree, author or committer, a malformed line, or a name, email, date or message that is not UTF-8 is Failed.
pub(crate) fn parse_commit_details(stdout: &[u8], commit: &Revision) -> Result<CommitDetails, VcsError> {
    let object = commit_object(stdout, commit)?;
    let blank = find(object, b"\n\n").ok_or_else(|| VcsError::Failed("commit has no message".into()))?;
    let message = String::from_utf8(object[blank + 2..].to_vec())
        .map_err(|_| VcsError::Failed("commit message is not UTF-8".into()))?;
    let (mut tree, mut parents, mut author, mut committer) = (None, Vec::new(), None, None);
    for line in object[..blank].split(|&b| b == b'\n') {
        match header_field(line) {
            (b"tree", value) if tree.is_none() => tree = Some(object_id(value, "tree")?),
            (b"parent", value) => parents.push(object_id(value, "parent")?),
            (b"author", value) if author.is_none() => author = Some(person(value, "author")?),
            (b"committer", value) if committer.is_none() => committer = Some(person(value, "committer")?),
            _ => {}
        }
    }
    Ok(CommitDetails {
        tree: tree.ok_or_else(|| VcsError::Failed("commit has no tree".into()))?,
        parents,
        author: author.ok_or_else(|| VcsError::Failed("commit has no author".into()))?,
        committer: committer.ok_or_else(|| VcsError::Failed("commit has no committer".into()))?,
        message,
    })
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

/// `<name> <<email>> <date>`: the email between the first `<` and the first `>` after it, the name before that `<`
/// less its one separating space, the date after `> `.
fn person(value: &[u8], role: &str) -> Result<Person, VcsError> {
    let malformed = || VcsError::Failed(format!("malformed {role} line").into());
    let open = value.iter().position(|&b| b == b'<').ok_or_else(malformed)?;
    let close = open + value[open..].iter().position(|&b| b == b'>').ok_or_else(malformed)?;
    let name = value[..open].strip_suffix(b" ").ok_or_else(malformed)?;
    let date = value[close + 1..].strip_prefix(b" ").ok_or_else(malformed)?;
    let text = |bytes: &[u8]| {
        String::from_utf8(bytes.to_vec()).map_err(|_| VcsError::Failed(format!("{role} is not UTF-8").into()))
    };
    Ok(Person { name: text(name)?, email: text(&value[open + 1..close])?, date: text(date)? })
}

/// Where `needle` first starts in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}
