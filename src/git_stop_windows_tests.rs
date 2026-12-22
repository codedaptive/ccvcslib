// codechi:test zit
//! Real git and hook processes under a stopped call, on Windows: the hook's child runs in the git's job object
//! (`WindowsJob`), and the stop ends the job.
//! Uses `unsafe` for kernel32's `OpenProcess`, `WaitForSingleObject` and `CloseHandle`, declared here since std can
//! probe only a process it started itself and the hook's child is not one; the crate takes no dependency for it, and
//! the crate's own declarations (`windows_job.rs`, `windows_process_cpu.rs`) are private to their modules.
//!
//! Git for Windows runs a `#!/bin/sh` hook through its own MSYS sh, where `$!` is an MSYS pid. The hook writes
//! `/proc/$!/winpid` instead. As read from the MSYS runtime, not yet seen on a Windows run (Orc's CI run confirms it):
//! that file gives the child's Windows pid; before the child's `exec` it is the forked sh, which stays to wait for the
//! exec'd `sleep`, and after it the `sleep` itself; either is a process the hook started, in the git's job, that lives
//! as long as `sleep` does.

#![cfg(windows)]

use crate::call_scope::CallScope;
use crate::git_hook_run::git_hook_run;
use crate::stop_test_deadlines::STOP_DEADLINES;
use crate::stop_test_repo::stop_test_repo;
use crate::test_temp_dir::TempDir;
use crate::{CallControl, CancelHandle, GitEnvPolicy, Stop, VcsError};
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// How long the hook's child has, from the stop, to be gone.
const GIVE_UP: Duration = Duration::from_secs(10);
/// How often the pid file and the child are looked at.
const POLL: Duration = Duration::from_millis(20);

/// Access right that lets `WaitForSingleObject` wait on a process.
const SYNCHRONIZE: u32 = 0x0010_0000;
/// `WaitForSingleObject`'s answer when the process has ended.
const WAIT_OBJECT_0: u32 = 0;
/// `WaitForSingleObject`'s answer when the process still runs at the end of the wait.
const WAIT_TIMEOUT: u32 = 0x102;
/// `OpenProcess`'s last error when no process has the pid.
const ERROR_INVALID_PARAMETER: i32 = 87;

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
    fn WaitForSingleObject(object: *mut c_void, milliseconds: u32) -> u32;
    fn CloseHandle(object: *mut c_void) -> i32;
}

/// Writes the pre-commit hook: it starts `sleep 30` in the background, writes the child's Windows pid to `pidfile`,
/// then runs `last` (`wait`, or `exit 0` to leave the child holding the output pipe). The path is given to sh with
/// forward slashes, which MSYS takes for a Windows drive path.
fn write_hook(repo: &Path, pidfile: &Path, last: &str) {
    let quoted = pidfile.to_str().unwrap().replace('\\', "/").replace('\'', "'\\''");
    let script = format!("#!/bin/sh\nsleep 30 &\ncat /proc/$!/winpid > '{quoted}'\n{last}\n");
    fs::write(repo.join(".git/hooks/pre-commit"), script).unwrap();
}

/// The pid the hook wrote, read once. None when the file is missing or empty: the shell's `>` creates it before `cat`
/// writes the pid, so a stop between the two leaves it empty.
fn written_pid(pidfile: &Path) -> Option<u32> {
    fs::read_to_string(pidfile).ok()?.trim().parse().ok()
}

/// The pid the hook wrote, once it has written it; None if it has not within `bound`.
fn wait_for_pid(pidfile: &Path, bound: Duration) -> Option<u32> {
    let until = Instant::now() + bound;
    loop {
        if let Some(pid) = written_pid(pidfile) {
            return Some(pid);
        }
        if Instant::now() >= until {
            return None;
        }
        thread::sleep(POLL);
    }
}

/// Whether process `pid` runs: Some(true) while it runs, Some(false) when no process has the pid or the one that has
/// it has ended, None when the probe cannot tell (it cannot be opened for another reason, or the wait fails).
fn runs(pid: u32) -> Option<bool> {
    // SAFETY: `OpenProcess` takes plain integers and touches no memory of this process; pid was supplied by our hook.
    let process = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
    if process.is_null() {
        return (std::io::Error::last_os_error().raw_os_error() == Some(ERROR_INVALID_PARAMETER)).then_some(false);
    }
    // SAFETY: `process` is the open handle just made; a zero wait only reads its state, and it is closed once, here.
    let waited = unsafe {
        let waited = WaitForSingleObject(process, 0);
        CloseHandle(process);
        waited
    };
    match waited {
        WAIT_TIMEOUT => Some(true),
        WAIT_OBJECT_0 => Some(false),
        _ => None,
    }
}

/// Whether process `pid` is gone by `until`, probed every `POLL`.
fn gone_by(pid: u32, until: Instant) -> bool {
    loop {
        if runs(pid) == Some(false) {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        thread::sleep(POLL);
    }
}

/// What the watcher saw of the hook's child.
enum Seen {
    /// No pid known to precede the stop: the stop came first, or the pid came too close to it to tell.
    NoPid,
    /// The pid named a running process before the stop, and it was gone within `GIVE_UP` of the stop.
    Gone,
    /// The pid, written before the stop, named no running process then.
    NotRunning(u32),
    /// The child still ran `GIVE_UP` after the stop.
    StillThere(u32),
}

/// Watches the hook's child on a thread beside the call. `stop_at` is taken before the call is armed, so it is no
/// later than the call's deadline and anything seen before it precedes the stop: the pid's process must run then.
/// The child's `GIVE_UP` runs from `stop_at`, not from the call's return: a stop that did nothing leaves the call
/// waiting for the hook and its 30 s child, which then outlives the give-up. `returned` says the call has returned.
fn watch_from_stop(pidfile: &Path, stop_at: Instant, returned: &AtomicBool) -> Seen {
    let pid = loop {
        if let Some(pid) = written_pid(pidfile) {
            break pid;
        }
        if Instant::now() >= stop_at || returned.load(Ordering::SeqCst) {
            return Seen::NoPid;
        }
        thread::sleep(POLL);
    };
    // The read and the probe each count only before `stop_at`; at or after it the stop may have come first.
    if Instant::now() >= stop_at {
        return Seen::NoPid;
    }
    let ran = runs(pid) == Some(true);
    if Instant::now() >= stop_at {
        return Seen::NoPid;
    }
    if !ran {
        return Seen::NotRunning(pid);
    }
    if gone_by(pid, stop_at + GIVE_UP) {
        Seen::Gone
    } else {
        Seen::StillThere(pid)
    }
}

/// Runs the hook ending in `last` under each of `STOP_DEADLINES` in turn, until one lets it write its child's pid
/// before the stop; asserts the call answers stopped by its deadline, and the child ran before the stop and is gone
/// within `GIVE_UP` of it.
fn deadline_stops_hook_ending_in(tag: &str, last: &str) {
    for deadline in STOP_DEADLINES {
        let tmp = TempDir::new(tag);
        let repo = tmp.join("repo");
        let pidfile = tmp.join("child.pid");
        stop_test_repo(&repo);
        write_hook(&repo, &pidfile, last);

        let control = CallControl::default().deadline(deadline);
        let stop_at = Instant::now() + deadline;
        let _scope = CallScope::enter(&control);
        let returned = AtomicBool::new(false);
        let seen = thread::scope(|scope| {
            let watcher = scope.spawn(|| watch_from_stop(&pidfile, stop_at, &returned));
            let answer = git_hook_run(GitEnvPolicy::Hook, &repo, &["hook", "run", "pre-commit"], &[]);
            returned.store(true, Ordering::SeqCst);
            assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
            assert_eq!(CallScope::stopped(), Some(Stop::DeadlinePassed));
            watcher.join().unwrap()
        });
        match seen {
            Seen::Gone => return,
            Seen::NotRunning(pid) => panic!("hook child {pid} did not run before the stop"),
            Seen::StillThere(pid) => panic!("hook child {pid} still runs {GIVE_UP:?} after the stop"),
            Seen::NoPid => {}
        }
    }
    panic!("the stop came before the hook wrote its child's pid at every deadline");
}

#[test]
fn deadline_stops_a_running_hook_and_its_child() {
    deadline_stops_hook_ending_in("stop-deadline", "wait");
}

#[test]
fn deadline_stops_a_call_whose_hook_left_a_child_on_the_pipe() {
    deadline_stops_hook_ending_in("stop-pipe", "exit 0");
}

#[test]
fn cancellation_stops_a_running_hook_and_its_child() {
    let tmp = TempDir::new("stop-cancel");
    let repo = tmp.join("repo");
    let pidfile = tmp.join("child.pid");
    stop_test_repo(&repo);
    write_hook(&repo, &pidfile, "wait");

    let handle = CancelHandle::new();
    let thread_handle = handle.clone();
    let thread_pidfile: PathBuf = pidfile.clone();
    let canceller = thread::spawn(move || {
        // Generous: nothing stops the hook until it is cancelled, so only a slow machine makes this wait long.
        let Some(pid) = wait_for_pid(&thread_pidfile, Duration::from_secs(120)) else {
            thread_handle.cancel();
            return None;
        };
        let ran = runs(pid) == Some(true);
        thread_handle.cancel();
        // The give-up runs from the cancel, beside the call: a cancel that did nothing leaves the call waiting for
        // the hook's 30 s child, which then outlives it.
        Some((pid, ran, gone_by(pid, Instant::now() + GIVE_UP)))
    });
    let control = CallControl::default().cancel(&handle);
    let _scope = CallScope::enter(&control);
    let answer = git_hook_run(GitEnvPolicy::Hook, &repo, &["hook", "run", "pre-commit"], &[]);
    let (pid, ran, gone) = canceller.join().unwrap().expect("hook did not write its child's pid");
    assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
    assert_eq!(CallScope::stopped(), Some(Stop::Cancelled));
    assert!(ran, "hook child {pid} did not run before the cancel");
    assert!(gone, "hook child {pid} still runs {GIVE_UP:?} after the cancel");
}
