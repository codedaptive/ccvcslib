//! `IgnorePattern`: one line of a `.gitignore` file, parsed as git parses it (gitignore(5)).

/// One pattern line. `glob` is the line with its leading `!`, one leading `/`, one trailing `/` and its unescaped
/// trailing spaces removed; its backslash escapes are kept, for `glob_matches` to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IgnorePattern {
    /// The pattern to match, as bytes: a line that is not UTF-8 is matched as bytes.
    pub(crate) glob: Vec<u8>,
    /// The line began with `!`: a match re-includes the path.
    pub(crate) negated: bool,
    /// The line held a `/` anywhere other than at its end (a leading `/` counts): `glob` matches the path relative
    /// to the pattern file's folder, not a name at any depth.
    pub(crate) anchored: bool,
    /// The line ended in `/`: it matches folders only.
    pub(crate) folder_only: bool,
}
