//! `windows_process_cpu`: the CPU time a process has used so far on Windows, for `read_child_activity`.
//!
//! Uses `unsafe` for kernel32's `OpenProcess`, `GetProcessTimes` and `CloseHandle`, declared here since std has no
//! way to read another process's CPU time and the crate takes no dependency for it.

#![cfg(windows)]

use std::ffi::c_void;

/// A kernel object handle, as kernel32 takes and answers it.
type Handle = *mut c_void;

/// `PROCESS_QUERY_LIMITED_INFORMATION`: the least access `GetProcessTimes` needs, granted for more processes than
/// the full `PROCESS_QUERY_INFORMATION`.
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

/// Win32's `FILETIME`: a count of 100 ns units split into two 32-bit halves.
#[repr(C)]
#[derive(Default)]
struct FileTime {
    low: u32,
    high: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(desired_access: u32, inherit_handle: i32, process_id: u32) -> Handle;
    fn GetProcessTimes(
        process: Handle,
        creation: *mut FileTime,
        exit: *mut FileTime,
        kernel: *mut FileTime,
        user: *mut FileTime,
    ) -> i32;
    fn CloseHandle(object: Handle) -> i32;
}

/// The kernel plus user CPU time process `pid` has used so far, in 100 ns units. None when the process cannot be
/// opened (it is gone, or no process has that id) or its times cannot be read.
pub(crate) fn windows_process_cpu(pid: u32) -> Option<u64> {
    // SAFETY: plain values in, a handle or null out; the handle is not inherited.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return None;
    }
    let (mut creation, mut exit, mut kernel, mut user) =
        (FileTime::default(), FileTime::default(), FileTime::default(), FileTime::default());
    // SAFETY: `process` is the open handle just made, and each pointer is to a live, writable `FileTime` with the
    // layout of Win32's `FILETIME`.
    let read = unsafe { GetProcessTimes(process, &mut creation, &mut exit, &mut kernel, &mut user) };
    // SAFETY: `process` is open, and this is its only close.
    unsafe { CloseHandle(process) };
    (read != 0).then(|| ticks(&kernel).saturating_add(ticks(&user)))
}

/// The 100 ns units a `FileTime` holds.
fn ticks(time: &FileTime) -> u64 {
    (u64::from(time.high) << 32) | u64::from(time.low)
}
