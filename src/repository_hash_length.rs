//! `repository_hash_length`: the length of a repository's object ids, read from its `config` file.

/// The id length in bytes that `extensions.objectFormat` in `config` (the common dir's `config` file) names: absent or
/// `sha1` -> 20, `sha256` -> 32, any other value -> None, as is a file that is not UTF-8. Read from the `[extensions]`
/// section only, its name and the key matched case-insensitively; `[extensions "x"]` and `[extensions.x]` are
/// subsections, not it. A value is trimmed and may be double-quoted; `#` and `;` start a comment; the last one wins,
/// as git reads it.
pub(crate) fn repository_hash_length(config: &[u8]) -> Option<usize> {
    let mut in_extensions = false;
    let mut format = None;
    for raw in std::str::from_utf8(config).ok()?.lines() {
        let mut line = raw.trim();
        if let Some(header) = line.strip_prefix('[') {
            let (name, rest) = header.split_once(']').unwrap_or((header, ""));
            in_extensions = name.trim().eq_ignore_ascii_case("extensions");
            line = rest.trim();
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        if in_extensions && key.trim().eq_ignore_ascii_case("objectformat") {
            format = Some(config_value(value));
        }
    }
    match format {
        None | Some("sha1") => Some(20),
        Some("sha256") => Some(32),
        Some(_) => None,
    }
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
