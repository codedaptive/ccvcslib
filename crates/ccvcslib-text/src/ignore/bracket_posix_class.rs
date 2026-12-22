//! `bracket_posix_class`: a `[:name:]` item inside a wildmatch bracket class.

/// Reads the item at `glob[at]` (inside a bracket class) as a POSIX class `[:name:]`, for the byte `ch`.
/// - `Some(Some((hit, close)))`: a known class; `hit` is whether `ch` is in it, `close` the index of the item's `]`.
/// - `Some(None)`: not a POSIX class item (no `[:` at `at`, or the first `]` after it does not follow a `:` after the
///   `[:`), so its `[` is a literal byte of the set.
/// - `None`: the whole bracket class is malformed (no `]` after the `[:`, or an unknown name) and matches nothing.
pub(crate) fn bracket_posix_class(glob: &[u8], at: usize, ch: u8) -> Option<Option<(bool, usize)>> {
    if !glob[at..].starts_with(b"[:") {
        return Some(None);
    }
    let name_at = at + 2;
    let close = name_at + glob[name_at..].iter().position(|&b| b == b']')?;
    if close == name_at || glob[close - 1] != b':' {
        return Some(None);
    }
    Some(Some((posix_class(&glob[name_at..close - 1], ch)?, close)))
}

/// Whether `ch` is in the POSIX class `name` (ASCII only, as git's sane ctype); None for an unknown name.
fn posix_class(name: &[u8], ch: u8) -> Option<bool> {
    Some(match name {
        b"alnum" => ch.is_ascii_alphanumeric(),
        b"alpha" => ch.is_ascii_alphabetic(),
        b"blank" => matches!(ch, b' ' | b'\t'),
        b"cntrl" => ch.is_ascii_control(),
        b"digit" => ch.is_ascii_digit(),
        b"graph" => ch.is_ascii_graphic(),
        b"lower" => ch.is_ascii_lowercase(),
        b"print" => ch.is_ascii_graphic() || ch == b' ',
        b"punct" => ch.is_ascii_punctuation(),
        b"space" => matches!(ch, b' ' | b'\t' | b'\n' | b'\r'),
        b"upper" => ch.is_ascii_uppercase(),
        b"xdigit" => ch.is_ascii_hexdigit(),
        _ => return None,
    })
}
