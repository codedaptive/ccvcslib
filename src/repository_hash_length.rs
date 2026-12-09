//! `repository_hash_length`: the length of a repository's object ids, read from its `config` file.

use super::extensions_value::extensions_value;

/// The id length in bytes that `extensions.objectFormat` in `config` (the common dir's `config` file) names: absent or
/// `sha1` -> 20, `sha256` -> 32, any other value -> None, as is a file that is not UTF-8. The key is read as
/// `extensions_value` reads it: the last one set in the `[extensions]` section wins.
pub(crate) fn repository_hash_length(config: &[u8]) -> Option<usize> {
    match extensions_value(config, "objectformat").ok()? {
        None | Some("sha1") => Some(20),
        Some("sha256") => Some(32),
        Some(_) => None,
    }
}
