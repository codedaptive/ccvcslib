//! `read_push_records`: the output of `push_refs`' one `git push --porcelain` read as one outcome per push.

use super::git_reply::GitReply;
use super::push_record::push_record;
use super::reply_error::reply_error;
use super::{PushOutcome, RefPush, VcsError};

/// `stdout` read as lossy UTF-8, each line through `push_record`; each push's outcome is that of the record whose
/// ref is its `remote_ref`. When every push has a record, the outcomes in push order, whatever `status` (git exits
/// non-zero when any ref is refused). When a push has none, git refused before sending (a local pre-push hook, an
/// unknown remote): a non-zero `status` is `reply_error` of it and `stderr` (NotAWorkingCopy for a folder in no
/// repository, Failed with git's stderr and exit code), and exit 0 is Failed("no push record for <ref>") with no exit status.
pub(crate) fn read_push_records(
    status: Option<i32>,
    stdout: &[u8],
    stderr: &[u8],
    pushes: &[RefPush],
) -> Result<Vec<PushOutcome>, VcsError> {
    let stdout = String::from_utf8_lossy(stdout);
    let records: Vec<_> = stdout.lines().filter_map(push_record).collect();
    let mut outcomes = Vec::with_capacity(pushes.len());
    for push in pushes {
        let Some((_, outcome)) = records.iter().find(|(to, _)| *to == push.remote_ref) else {
            if status == Some(0) {
                return Err(VcsError::Failed(format!("no push record for {}", push.remote_ref).into()));
            }
            return Err(reply_error(GitReply::Exit { status, stderr: String::from_utf8_lossy(stderr).into_owned() }));
        };
        outcomes.push(outcome.clone());
    }
    Ok(outcomes)
}
