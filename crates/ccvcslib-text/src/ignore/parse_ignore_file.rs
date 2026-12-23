//! `parse_ignore_file`: the patterns of one `.gitignore` file, in file order.

use super::kept_length;
use ccvcslib_data::IgnorePattern;

/// The patterns `bytes` holds, in file order, read as git 2.56 reads a `.gitignore` (gitignore(5), dir.c). A
/// leading UTF-8 byte order mark is skipped; lines split on `\n`, each losing one trailing `\r`. A blank line or one
/// starting with `#` gives nothing. Trailing spaces are dropped unless the last one is escaped with `\`. Then a
/// leading `!` marks the pattern negated, one trailing `/` marks it folder-only, a `/` left anywhere marks it
/// anchored, and one leading `/` is dropped. A line with nothing left (only spaces, a lone `!` or `/`) gives
/// nothing. A leading `\` is kept in `glob`, so `\#a` is a pattern, not a comment, and `\!a` is not negated.
pub fn parse_ignore_file(bytes: &[u8]) -> Vec<IgnorePattern> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    bytes.split(|&b| b == b'\n').filter_map(parse_line).collect()
}

/// The pattern one line gives, None for a blank line, a comment or a line with nothing left.
fn parse_line(line: &[u8]) -> Option<IgnorePattern> {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    if line.first() == Some(&b'#') {
        return None;
    }
    let line = &line[..kept_length(line)];
    let (negated, line) = line.strip_prefix(b"!").map_or((false, line), |rest| (true, rest));
    let (folder_only, line) = line.strip_suffix(b"/").map_or((false, line), |rest| (true, rest));
    let anchored = line.contains(&b'/');
    let glob = line.strip_prefix(b"/").unwrap_or(line);
    (!glob.is_empty()).then(|| IgnorePattern { glob: glob.to_vec(), negated, anchored, folder_only })
}
