//! `WindowsJob::around`: a new job object with one git assigned to it.
//!
//! Uses `unsafe` for kernel32's job-object functions, declared in `windows_job.rs` (its header says why).
//! No sibling unit tests: it acts on a real process, which a unit test may not start.

use super::{AssignProcessToJobObject, CreateJobObjectW, WindowsJob};
use std::os::windows::io::AsRawHandle;
use std::process::Child;

impl WindowsJob {
    /// A new job with `child` assigned to it; None when the job cannot be made or `child` cannot be assigned (the
    /// job is then closed).
    pub(crate) fn around(child: &Child) -> Option<WindowsJob> {
        // SAFETY: both pointers are null, which the call takes as default security and no name.
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if handle.is_null() {
            return None;
        }
        let job = WindowsJob(handle);
        // SAFETY: `job.0` is the open job handle just made, and `child`'s process handle stays open while `child`
        // lives, which is across the call.
        let assigned = unsafe { AssignProcessToJobObject(job.0, child.as_raw_handle()) };
        (assigned != 0).then_some(job)
    }
}
