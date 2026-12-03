//! `WindowsJob`: the job object one git runs in on Windows, so a stop ends the git with every process it started.
//!
//! Uses `unsafe` for kernel32's job-object functions, declared here since std has no way to group processes on
//! Windows and the crate takes no dependency for it. No sibling unit tests: it acts on a real process, which a unit
//! test may not start.
//!
//! The job is assigned just after the spawn returns, so a process the git starts in that instant runs outside it and a
//! stop does not reach it.

#![cfg(windows)]

use std::ffi::c_void;
use std::os::windows::io::AsRawHandle;
use std::process::Child;

/// A kernel object handle, as kernel32 takes and answers it.
type Handle = *mut c_void;

#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> Handle;
    fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
    fn TerminateJobObject(job: Handle, exit_code: u32) -> i32;
    fn CloseHandle(object: Handle) -> i32;
}

/// An open, unnamed job object holding one git and every process it starts after it was assigned. Made without
/// `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, so closing it (on drop) ends nothing: a run that ended normally leaves no
/// process killed.
pub(crate) struct WindowsJob(Handle);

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

    /// Ends every process in the job, each with exit code 1; a failure is ignored (the caller then waits for git).
    pub(crate) fn end(&self) {
        // SAFETY: `self.0` is an open job handle, closed only when `self` is dropped.
        unsafe { TerminateJobObject(self.0, 1) };
    }
}

impl Drop for WindowsJob {
    /// Closes the job's handle; the processes still in it run on.
    fn drop(&mut self) {
        // SAFETY: `self.0` is an open job handle, and this is its only close.
        unsafe { CloseHandle(self.0) };
    }
}
