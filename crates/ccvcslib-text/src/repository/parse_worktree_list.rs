//! `parse_worktree_list`: `git worktree list --porcelain` output as sibling working copies.

use ccvcslib_data::{Revision, SiblingWorkingCopy};
use std::path::PathBuf;

/// One block per worktree, blank-line separated, starting with `worktree <path>`; `HEAD <sha>` follows unless the
/// entry is bare, then `branch <full ref>` unless it is detached (git prints `detached`) or bare. Lines may end in
/// CRLF. The root is the path as printed; a `bare` line, a missing HEAD or an empty one leaves no revision; a `bare`
/// line or a missing branch line leaves no branch; lines outside a block are ignored.
pub fn parse_worktree_list(output: &str) -> Vec<SiblingWorkingCopy> {
    let mut entries: Vec<SiblingWorkingCopy> = Vec::new();
    let mut in_block = false;
    for line in output.lines() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(path) = line.strip_prefix("worktree ") {
            entries.push(SiblingWorkingCopy { root: PathBuf::from(path), revision: None, branch: None });
            in_block = true;
        } else if line.is_empty() {
            in_block = false;
        } else if let (true, Some(current)) = (in_block, entries.last_mut()) {
            if let Some(head) = line.strip_prefix("HEAD ") {
                let head = head.trim();
                current.revision = (!head.is_empty()).then(|| Revision(head.to_string()));
            } else if let Some(branch) = line.strip_prefix("branch ") {
                current.branch = Some(branch.to_string());
            } else if line == "bare" {
                current.revision = None;
                current.branch = None;
            }
        }
    }
    entries
}
