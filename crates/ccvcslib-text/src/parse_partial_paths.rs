//! `parse_partial_paths`: two `git sparse-checkout list` answers as a partial working copy's cone folders.

use super::path_from_bytes::path_from_bytes;
use super::unquote_c_path::unquote_c_path;
use ccvcslib_data::VcsError;
use std::path::PathBuf;

/// `cone` is what `sparse-checkout list` prints with cone mode forced on, `patterns` what it prints with cone mode
/// forced off (the raw patterns). In cone mode the two differ: `cone` names folders, `patterns` holds the `/*` and
/// `!/*/` lines git writes for every cone. When the patterns are not cone patterns, git warns on stderr (which a
/// successful run does not keep) and prints the raw patterns for both, so a non-empty `cone` equal to `patterns` is
/// Failed("not cone mode"). Otherwise each non-empty line of `cone` is one folder, in git's order: a line starting
/// with `"` is C-quoted (Failed("badly quoted path") when it is not well formed), any other is the name itself.
pub fn parse_partial_paths(cone: &[u8], patterns: &[u8]) -> Result<Vec<PathBuf>, VcsError> {
    if !cone.is_empty() && cone == patterns {
        return Err(VcsError::Failed("not cone mode".into()));
    }
    cone.split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| match line.first() {
            Some(b'"') => unquote_c_path(line)
                .ok_or_else(|| VcsError::Failed("badly quoted path".into()))
                .and_then(|bytes| path_from_bytes(&bytes)),
            _ => path_from_bytes(line),
        })
        .collect()
}
