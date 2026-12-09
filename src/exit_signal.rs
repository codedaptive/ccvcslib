//! `exit_signal`: the signal that ended a process, where the system has signals.

use std::process::ExitStatus;

/// The signal number that ended the process `status` belongs to, on Unix; None when it exited with a code.
#[cfg(unix)]
pub(crate) fn exit_signal(status: &ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(status)
}

/// Always None off Unix: a killed process there has an exit code, which `ExitStatus::code` gives.
#[cfg(not(unix))]
pub(crate) fn exit_signal(_status: &ExitStatus) -> Option<i32> {
    None
}
