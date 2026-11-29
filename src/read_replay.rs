//! `read_replay`: the exit and output of `git replay --ref-action=print` read as a `ReplayOutcome`.

use super::exit_error_with_stdout::exit_error_with_stdout;
use super::is_full_revision_id::is_full_revision_id;
use super::{Expected, RefMove, ReplayOutcome, Revision, VcsError};

/// Reads git's exit `status`, `stdout` and `stderr`. Exit 0: each `update <ref> <new> <old>` line, line-feed ended,
/// is `RefMove { name: <ref>, expected: At(<old>), new: Some(<new>) }` in git's order, and empty stdout is Moves with
/// none; a line of another shape or with an id that is not full, a missing final line feed, or stdout that is not
/// UTF-8 is Failed naming it, with no exit status. Exit 1 with empty stdout and stderr is Conflicted (replay prints
/// nothing on a conflict). Any other exit, or exit 1 with output, is git's failure (`exit_error_with_stdout`).
pub(crate) fn read_replay(status: Option<i32>, stdout: &[u8], stderr: &[u8]) -> Result<ReplayOutcome, VcsError> {
    match status {
        Some(0) => ref_moves(stdout).map(ReplayOutcome::Moves),
        Some(1) if stdout.is_empty() && stderr.is_empty() => Ok(ReplayOutcome::Conflicted),
        _ => Err(exit_error_with_stdout(status, stdout, stderr)),
    }
}

/// Each line of `stdout` read by `ref_move`; empty stdout is none.
fn ref_moves(stdout: &[u8]) -> Result<Vec<RefMove>, VcsError> {
    let text = std::str::from_utf8(stdout).map_err(|_| {
        VcsError::Failed(format!("replay answered text that is not UTF-8: {:?}", String::from_utf8_lossy(stdout)).into())
    })?;
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let Some(lines) = text.strip_suffix('\n') else {
        return Err(VcsError::Failed(format!("replay answer lacks its final line feed: {text:?}").into()));
    };
    lines.split('\n').map(ref_move).collect()
}

/// One `update <ref> <new> <old>` line, both ids full, as the move from `<old>` to `<new>`.
fn ref_move(line: &str) -> Result<RefMove, VcsError> {
    match line.split(' ').collect::<Vec<_>>()[..] {
        ["update", name, new, old] if is_full_revision_id(new) && is_full_revision_id(old) => Ok(RefMove {
            name: name.to_string(),
            expected: Expected::At(Revision(old.to_string())),
            new: Some(Revision(new.to_string())),
        }),
        _ => Err(VcsError::Failed(format!("replay answered a line that is not a ref update: {line:?}").into())),
    }
}
