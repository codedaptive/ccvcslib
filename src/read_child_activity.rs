//! Reading what a running process is doing, for `wait_bounded`.
//!
//! Uses `unsafe` on macOS, for libc's `proc_pidinfo` and the buffer it fills, since std has no way to read another
//! process's usage or scheduling state before it exits. The Windows reading's `unsafe` is in `windows_process_cpu`.

use super::ChildActivity;
#[cfg(target_os = "linux")]
use super::activity_from_proc_stats::activity_from_proc_stats;
#[cfg(windows)]
use super::windows_process_cpu::windows_process_cpu;

/// The activity of process `pid` now. None when the process cannot be read: it is gone, or (on macOS) it has
/// exited and is not yet reaped, or the kernel will not describe it at the moment (seen on macOS, under a
/// heavy load, for a git child that `try_wait` reported running for 5 s). Windows reads CPU time only, so its
/// readings are never runnable. A platform with no reading (anything but macOS, Linux and Windows) answers None
/// for every process, which `wait_bounded` never counts as stuck.
#[cfg(not(windows))]
pub(crate) fn read_child_activity(pid: u32) -> Option<ChildActivity> {
    read(i32::try_from(pid).ok()?)
}

/// The CPU time `windows_process_cpu` reads; only CPU time is read on Windows, so `runnable` is always false.
#[cfg(windows)]
pub(crate) fn read_child_activity(pid: u32) -> Option<ChildActivity> {
    windows_process_cpu(pid).map(|cpu| ChildActivity {
        cpu,
        runnable: false,
    })
}

/// `proc_pidinfo(PROC_PIDTASKINFO)`: the task's CPU totals and how many of its threads are running, which
/// mach counts as running whether on a CPU or waiting in the run queue for one.
#[cfg(target_vendor = "apple")]
fn read(pid: i32) -> Option<ChildActivity> {
    let mut info = std::mem::MaybeUninit::<libc::proc_taskinfo>::zeroed();
    let size = std::mem::size_of::<libc::proc_taskinfo>();
    // SAFETY: `info` is a writable buffer of `size` bytes, as the call is told, and lives across it.
    let written = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTASKINFO,
            0,
            info.as_mut_ptr().cast::<libc::c_void>(),
            i32::try_from(size).ok()?,
        )
    };
    if usize::try_from(written).ok()? < size {
        return None;
    }
    // SAFETY: the call wrote the whole buffer (and zeroed() already made every byte valid).
    let info = unsafe { info.assume_init() };
    Some(ChildActivity {
        cpu: info.pti_total_user.saturating_add(info.pti_total_system),
        runnable: info.pti_numrunning > 0,
    })
}

/// cpu from `/proc/<pid>/stat`, the leader's stat, which counts the whole process; runnable when the leader's
/// state or the state of any task under `/proc/<pid>/task` is `R`. A task that exits between the listing and its
/// read is skipped, and a listing that fails leaves the leader's own state.
#[cfg(target_os = "linux")]
fn read(pid: i32) -> Option<ChildActivity> {
    let leader = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let tasks: Vec<String> = std::fs::read_dir(format!("/proc/{pid}/task"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| std::fs::read_to_string(entry.path().join("stat")).ok())
        .collect();
    activity_from_proc_stats(&leader, tasks.iter().map(String::as_str))
}

#[cfg(not(any(target_vendor = "apple", target_os = "linux", windows)))]
fn read(_pid: i32) -> Option<ChildActivity> {
    None
}
