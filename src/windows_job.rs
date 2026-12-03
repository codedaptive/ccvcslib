//! `WindowsJob`: the job object one git runs in on Windows, so a stop ends the git with every process it started.
//!
//! Uses `unsafe` for kernel32's job-object functions, declared here since std has no way to group processes on
//! Windows and the crate takes no dependency for it. No sibling unit tests: it acts on a real process, which a unit
//! test may not start. Each method and `Drop` sits in its own child module in `windows_job/`, so they reach the
//! private handle and the kernel32 declarations without widening them.
//!
//! The job is assigned just after the spawn returns, so a process the git starts in that instant runs outside it and a
//! stop does not reach it.

#![cfg(windows)]

use std::ffi::c_void;

mod around;
mod drop;
mod end;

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
