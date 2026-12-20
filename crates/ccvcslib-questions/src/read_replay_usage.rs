//! `read_replay_usage`: the exit and output of `git replay -h` read as a `ReplayUsage`.

use super::exit_error_with_stdout::exit_error_with_stdout;
use ccvcslib_data::ReplayUsage;
use ccvcslib_data::VcsError;

/// Reads git's exit `status`, `stdout` and `stderr`. Exit 129 or 0 with replay's usage, stdout or stderr holding
/// `git replay`, is Present, `ref_action` true when that usage names `--ref-action`: older gits exit 129 for `-h`, and
/// git 2.56's replay exits 0. Output saying `'replay' is not a git command`, whatever the exit code, is Missing; when a
/// signal ended git (`status` None) it is never Missing. Anything else is Failed: exit 0 with no exit status and the
/// output in its message; another exit, or a signal, with git's exit code (None for a signal) and words
/// (`exit_error_with_stdout`).
pub(crate) fn read_replay_usage(status: Option<i32>, stdout: &[u8], stderr: &[u8]) -> Result<ReplayUsage, VcsError> {
    let text = [String::from_utf8_lossy(stdout), String::from_utf8_lossy(stderr)].concat();
    match status {
        Some(0 | 129) if text.contains("git replay") => {
            Ok(ReplayUsage::Present { ref_action: text.contains("--ref-action") })
        }
        Some(_) if text.contains("'replay' is not a git command") => Ok(ReplayUsage::Missing),
        Some(0) => Err(VcsError::Failed(format!("replay -h exited 0 with no usage: {:?}", text.trim()).into())),
        _ => Err(exit_error_with_stdout(status, stdout, stderr)),
    }
}
