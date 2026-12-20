//! `read_push_records`: the output of `push_refs`' one `git push --porcelain` read as one outcome per push.

use ccvcslib_run_api::GitReply;
use ccvcslib_text::push_record;
use ccvcslib_run_api::reply_error;
use ccvcslib_data::{PushOutcome, RefPush, VcsError};

/// A `status` of None (a signal ended git) is Failed with git's stderr and no exit status (`reply_error`), whatever
/// stdout holds: git may have printed every record before the signal. Otherwise `stdout` is read as lossy UTF-8, each
/// line through `push_record`; each push's outcome is that of the record whose ref is its `remote_ref`. When every
/// push has a record, the outcomes in push order, whatever exit code (git exits non-zero when any ref is refused).
/// When a push has none, git refused before sending (a local pre-push hook, an unknown remote): a non-zero exit is
/// `reply_error` of it and `stderr` (NotAWorkingCopy for a folder in no repository, Failed with git's stderr and exit
/// code), and exit 0 is Failed("no push record for <ref>") with no exit status.
pub(crate) fn read_push_records(
    status: Option<i32>,
    stdout: &[u8],
    stderr: &[u8],
    pushes: &[RefPush],
) -> Result<Vec<PushOutcome>, VcsError> {
    let exit_error = || {
        let stderr = String::from_utf8_lossy(stderr).into_owned();
        reply_error(GitReply::Exit { status, stderr, args: Vec::new(), signal: None })
    };
    if status.is_none() {
        return Err(exit_error());
    }
    let stdout = String::from_utf8_lossy(stdout);
    let records: Vec<_> = stdout.lines().filter_map(push_record).collect();
    let mut outcomes = Vec::with_capacity(pushes.len());
    for push in pushes {
        let Some((_, outcome)) = records.iter().find(|(to, _)| *to == push.remote_ref) else {
            if status == Some(0) {
                return Err(VcsError::Failed(format!("no push record for {}", push.remote_ref).into()));
            }
            return Err(exit_error());
        };
        outcomes.push(outcome.clone());
    }
    Ok(outcomes)
}
