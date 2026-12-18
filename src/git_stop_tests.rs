// codechi:test zit
//! Real git and hook processes under a stopped call.
//! `kill(pid, 0)` requires unsafe: it probes whether the hook's child still exists.

#![cfg(unix)]

use crate::call_scope::CallScope;
use crate::git_hook_run::git_hook_run;
use crate::stop_test_deadlines::STOP_DEADLINES;
use crate::stop_test_repo::stop_test_repo;
use crate::test_temp_dir::TempDir;
use crate::{CallControl, CancelHandle, GitEnvPolicy, Stop, VcsError};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// How long the hook's child has, from the stop, to be gone.
const GIVE_UP: Duration = Duration::from_secs(10);
/// How often the pid file and the child are looked at.
const POLL: Duration = Duration::from_millis(20);

/// Writes the pre-commit hook: it starts `sleep 30` in the background, writes the child's pid to `pidfile`, then runs
/// `last` (`wait`, or `exit 0` to leave the child holding the output pipe).
fn write_hook(repo: &Path, pidfile: &Path, last: &str) {
    let hook = repo.join(".git/hooks/pre-commit");
    let quoted = pidfile.to_str().unwrap().replace('\'', "'\\''");
    fs::write(&hook, format!("#!/bin/sh\nsleep 30 &\necho $! > '{quoted}'\n{last}\n")).unwrap();
    fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
}

/// The pid the hook wrote, read once. None when the file is missing or empty: the shell's `>` creates it before `echo`
/// writes the pid, so a stop between the two leaves it empty.
fn written_pid(pidfile: &Path) -> Option<libc::pid_t> {
    fs::read_to_string(pidfile).ok()?.trim().parse().ok()
}

/// The pid the hook wrote, once it has written it; None if it has not within `bound`.
fn wait_for_pid(pidfile: &Path, bound: Duration) -> Option<libc::pid_t> {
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

/// Whether process `pid` exists: Some(true) when signal 0 reaches it, Some(false) when no process has the pid
/// (`ESRCH`), None when the probe cannot tell.
fn exists(pid: libc::pid_t) -> Option<bool> {
    // Signal zero only probes the process; pid was supplied by our hook.
    if unsafe { libc::kill(pid, 0) } == 0 {
        return Some(true);
    }
    (std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)).then_some(false)
}

/// Whether process `pid` is gone by `until`, probed every `POLL`.
fn gone_by(pid: libc::pid_t, until: Instant) -> bool {
    loop {
        if exists(pid) == Some(false) {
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
    /// The pid named a process before the stop, and it was gone within `GIVE_UP` of the stop.
    Gone,
    /// The pid, written before the stop, named no process then.
    NotThere(libc::pid_t),
    /// The child still existed `GIVE_UP` after the stop.
    StillThere(libc::pid_t),
}

/// Watches the hook's child on a thread beside the call. `stop_at` is taken before the call is armed, so it is no
/// later than the call's deadline and anything seen before it precedes the stop: the pid's process must exist then.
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
    let existed = exists(pid) == Some(true);
    if Instant::now() >= stop_at {
        return Seen::NoPid;
    }
    if !existed {
        return Seen::NotThere(pid);
    }
    if gone_by(pid, stop_at + GIVE_UP) {
        Seen::Gone
    } else {
        Seen::StillThere(pid)
    }
}

/// Runs the hook ending in `last` under each of `STOP_DEADLINES` in turn, until one lets it write its child's pid
/// before the stop; asserts the call answers stopped by its deadline, and the child existed before the stop and is
/// gone within `GIVE_UP` of it.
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
            Seen::NotThere(pid) => panic!("hook child {pid} did not exist before the stop"),
            Seen::StillThere(pid) => panic!("hook child {pid} still exists {GIVE_UP:?} after the stop"),
            Seen::NoPid => {}
        }
    }
    panic!("the stop came before the hook wrote its child's pid at every deadline");
}

// The hook is a shell script and its process group is Unix-specific.
#[cfg(unix)]
#[test]
fn deadline_stops_a_running_hook_and_its_child() {
    deadline_stops_hook_ending_in("stop-deadline", "wait");
}

// The hook is a shell script and its process group is Unix-specific.
#[cfg(unix)]
#[test]
fn deadline_stops_a_call_whose_hook_left_a_child_on_the_pipe() {
    deadline_stops_hook_ending_in("stop-pipe", "exit 0");
}

// The hook is a shell script and its process group is Unix-specific.
#[cfg(unix)]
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
        let existed = exists(pid) == Some(true);
        thread_handle.cancel();
        // The give-up runs from the cancel, beside the call: a cancel that did nothing leaves the call waiting for
        // the hook's 30 s child, which then outlives it.
        Some((pid, existed, gone_by(pid, Instant::now() + GIVE_UP)))
    });
    let control = CallControl::default().cancel(&handle);
    let _scope = CallScope::enter(&control);
    let answer = git_hook_run(GitEnvPolicy::Hook, &repo, &["hook", "run", "pre-commit"], &[]);
    let (pid, existed, gone) = canceller.join().unwrap().expect("hook did not write its child's pid");
    assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
    assert_eq!(CallScope::stopped(), Some(Stop::Cancelled));
    assert!(existed, "hook child {pid} did not exist before the cancel");
    assert!(gone, "hook child {pid} still exists {GIVE_UP:?} after the cancel");
}
