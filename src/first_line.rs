//! `first_line`: a file's first line, as git reads a one-line file such as `commondir` or a `.git` pointer.

/// The bytes up to the first `\n` (all of them when there is none), trailing whitespace dropped (`str::trim_end`);
/// None when that line is not UTF-8 or is empty after the trim.
pub(crate) fn first_line(bytes: &[u8]) -> Option<&str> {
    let line = bytes.iter().position(|&b| b == b'\n').map_or(bytes, |end| &bytes[..end]);
    let line = std::str::from_utf8(line).ok()?.trim_end();
    (!line.is_empty()).then_some(line)
}
