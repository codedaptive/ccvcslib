//! `extensions_value`: the value a repository's `config` file sets for one key of its `[extensions]` section.

/// The value the last `key = value` line under an `[extensions]` header in `config` (the common dir's `config` file)
/// sets for `key`, as git reads it; Ok(None) when no such line sets it, Err when `config` is not UTF-8. The section
/// name and `key` are matched case-insensitively; `[extensions "x"]` and `[extensions.x]` are subsections, not it; a
/// `key = value` after a header's `]` counts. A value is trimmed and may be double-quoted; `#` and `;` start a
/// comment.
pub(crate) fn extensions_value<'a>(config: &'a [u8], key: &str) -> Result<Option<&'a str>, std::str::Utf8Error> {
    let mut in_extensions = false;
    let mut found = None;
    for raw in std::str::from_utf8(config)?.lines() {
        let mut line = raw.trim();
        if let Some(header) = line.strip_prefix('[') {
            let (name, rest) = header.split_once(']').unwrap_or((header, ""));
            in_extensions = name.trim().eq_ignore_ascii_case("extensions");
            line = rest.trim();
        }
        let Some((name, value)) = line.split_once('=') else { continue };
        if in_extensions && name.trim().eq_ignore_ascii_case(key) {
            found = Some(config_value(value));
        }
    }
    Ok(found)
}

/// A value as written after `=`: the text inside double quotes when it starts with one, else up to the first comment
/// mark; trimmed either way.
fn config_value(value: &str) -> &str {
    let value = value.trim_start();
    if let Some(quoted) = value.strip_prefix('"') {
        return quoted.split_once('"').map_or(quoted, |(inside, _)| inside).trim();
    }
    value.split(['#', ';']).next().unwrap_or("").trim()
}
