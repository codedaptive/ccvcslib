//! `git_reply_from`: a git run's output, or its error, read as a `GitReply`.

use super::exit_signal::exit_signal;
use super::git_reply::GitReply;
use super::masked_args::masked_args;
use super::VcsError;
use std::ffi::OsStr;
use std::process::Output;

/// `output`, the result of running `git <args>`, read as a `GitReply`: its stdout on exit 0; on any other exit its exit
/// code, stderr (as lossy UTF-8), `args` (`masked_args`) and the signal that ended it (`exit_signal`), dropping stdout;
/// Failed with the run's failure (which names the args) when git could not be started (`start_retry`) or its wait
/// failed (git was stopped and its exit is unknown, `git_wait`) or its output could not be read (a pipe, or a reader
/// thread that failed or panicked: `git_read_failure`), NotAWorkingCopy when the run's folder does not exist
/// or is not a folder, and Unavailable for any other error.
pub(crate) fn git_reply_from<S: AsRef<OsStr>>(output: Result<Output, VcsError>, args: &[S]) -> GitReply {
    let output = match output {
        Ok(output) => output,
        Err(VcsError::Unavailable) => return GitReply::Unavailable,
        Err(VcsError::Failed(failure)) => return GitReply::Failed(failure),
        Err(VcsError::NotAWorkingCopy) => return GitReply::NotAWorkingCopy,
        // A stop before a try to start git (`start_retry`), or while the readers are joined, is read as Unavailable
        // here: `GitVcsUnder::run` answers Stopped from the call scope.
        Err(VcsError::Stopped { .. }) => return GitReply::Unavailable,
    };
    if output.status.success() {
        return GitReply::Ok(output.stdout);
    }
    GitReply::Exit {
        status: output.status.code(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        args: masked_args(args),
        signal: exit_signal(&output.status),
    }
}
