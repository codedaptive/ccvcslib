//! `commit_headers`: a commit object's header lines as (key, value) pairs, and its stored message.

use ccvcslib_data::VcsError;

/// Each header line's key and value, in order.
type Fields<'a> = Vec<(&'a [u8], &'a [u8])>;

/// `object` is a commit's stored bytes. Its headers run to the first blank line, and the message is every byte
/// after it; when the headers end in a newline and have no blank line they run to the end, and there is no message
/// (None). Headers not ending in a newline are Failed("commit header is not terminated"). Each header line is split
/// at its first space into key and value; a continuation line starts with a space, so its key is empty.
pub(crate) fn commit_headers(object: &[u8]) -> Result<(Fields<'_>, Option<&[u8]>), VcsError> {
    let (head, message) = split_object(object)?;
    Ok((head.split(|&b| b == b'\n').map(header_field).collect(), message))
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

/// A header line split at its first space into key and value; a continuation line's key is empty.
fn header_field(line: &[u8]) -> (&[u8], &[u8]) {
    match line.iter().position(|&b| b == b' ') {
        Some(space) => (&line[..space], &line[space + 1..]),
        None => (line, &[]),
    }
}

/// Where `needle` first starts in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}
