//! `Drop` for `WindowsJob`: closing the job's handle.
//!
//! Uses `unsafe` for kernel32's job-object functions, declared in `windows_job.rs` (its header says why).
//! No sibling unit tests: it closes a real kernel32 job handle and acts on no process; a unit test may not open one.

use super::{CloseHandle, WindowsJob};

impl Drop for WindowsJob {
    /// Closes the job's handle; the processes still in it run on.
    fn drop(&mut self) {
        // SAFETY: `self.0` is an open job handle, and this is its only close.
        unsafe { CloseHandle(self.0) };
    }
}
