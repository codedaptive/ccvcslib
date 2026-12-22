//! `WindowsJob::end`: ending every process in the job.
//!
//! Uses `unsafe` for kernel32's job-object functions, declared in `windows_job.rs` (its header says why).
//! No sibling unit tests: it acts on a real process, which a unit test may not start.

use super::{TerminateJobObject, WindowsJob};

impl WindowsJob {
    /// Ends every process in the job, each with exit code 1; a failure is ignored (the caller then waits for git).
    pub(crate) fn end(&self) {
        // SAFETY: `self.0` is an open job handle, closed only when `self` is dropped.
        unsafe { TerminateJobObject(self.0, 1) };
    }
}
