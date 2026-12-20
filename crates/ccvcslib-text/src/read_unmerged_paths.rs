//! `read_unmerged_paths`: the paths `git ls-files --unmerged -z` names, each once.

use ccvcslib_data::VcsError;
use std::collections::HashSet;

/// Reads `ls-files --unmerged -z` output: NUL-ended records `<mode> SP <id> SP <stage> TAB <path>`, one per stage
/// of each unmerged path, so a path in conflict appears up to three times. Answers each path once, in the order git
/// first names it; empty output is an empty list. A record without a tab, or a path that is not UTF-8 (it could
/// not be given back faithfully as text), is Failed naming the record.
pub fn read_unmerged_paths(stdout: &[u8]) -> Result<Vec<String>, VcsError> {
    if stdout.is_empty() {
        return Ok(Vec::new());
    }
    let mut seen = HashSet::new();
    let mut paths = Vec::new();
    for record in stdout.strip_suffix(b"\0").unwrap_or(stdout).split(|byte| *byte == 0) {
        let Some(tab) = record.iter().position(|byte| *byte == b'\t') else {
            return Err(failed("unmerged record without a tab", record));
        };
        let Ok(path) = std::str::from_utf8(&record[tab + 1..]) else {
            return Err(failed("unmerged path is not UTF-8", record));
        };
        if seen.insert(path) {
            paths.push(path.to_owned());
        }
    }
    Ok(paths)
}

fn failed(what: &str, record: &[u8]) -> VcsError {
    VcsError::Failed(format!("{what}: {:?}", String::from_utf8_lossy(record)).into())
}
