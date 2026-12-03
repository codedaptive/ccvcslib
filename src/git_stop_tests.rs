//! Real git and hook processes under a stopped call.
//! `kill(pid, 0)` requires unsafe: it probes whether the hook's child still exists.

#![cfg(unix)]

use crate::call_scope::CallScope;
use crate::git_hook_run::git_hook_run;
use crate::stop_test_deadlines::STOP_DEADLINES;
use crate::test_temp_dir::TempDir;
use crate::{CallControl, CancelHandle, GitEnvPolicy, Stop, VcsError};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

fn init_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    let status = Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git init failed in {}", dir.display());
}

fn write_hook(repo: &Path, pidfile: &Path) {
    let hook = repo.join(".git/hooks/pre-commit");
    let quoted = pidfile.to_str().unwrap().replace('\'', "'\\''");
    fs::write(&hook, format!("#!/bin/sh\nsleep 30 &\necho $! > '{quoted}'\nwait\n")).unwrap();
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
        thread::sleep(Duration::from_millis(20));
    }
}

fn assert_child_gone(pid: libc::pid_t) {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        // Signal zero only probes the process; pid was supplied by our hook.
        let result = unsafe { libc::kill(pid, 0) };
        if result == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
            return;
        }
        assert!(Instant::now() < until, "hook child {pid} still exists");
        thread::sleep(Duration::from_millis(20));
    }
}

// The hook is a shell script and its process group is Unix-specific.
#[cfg(unix)]
#[test]
fn deadline_stops_a_running_hook_and_its_child() {
    for deadline in STOP_DEADLINES {
        let tmp = TempDir::new("stop-deadline");
        let repo = tmp.join("repo");
        let pidfile = tmp.join("child.pid");
        init_repo(&repo);
        write_hook(&repo, &pidfile);

        let control = CallControl::default().deadline(deadline);
        let _scope = CallScope::enter(&control);
        let answer = git_hook_run(GitEnvPolicy::Hook, &repo, &["hook", "run", "pre-commit"], &[]);
        assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
        assert_eq!(CallScope::stopped(), Some(Stop::DeadlinePassed));
        if let Some(pid) = written_pid(&pidfile) {
            assert_child_gone(pid);
            return;
        }
    }
    panic!("the stop came before the hook wrote its child's pid at every deadline");
}

// The hook is a shell script and its process group is Unix-specific.
#[cfg(unix)]
#[test]
fn deadline_stops_a_call_whose_hook_left_a_child_on_the_pipe() {
    for deadline in STOP_DEADLINES {
        let tmp = TempDir::new("stop-pipe");
        let repo = tmp.join("repo");
        let pidfile = tmp.join("child.pid");
        init_repo(&repo);
        let hook = repo.join(".git/hooks/pre-commit");
        let quoted = pidfile.to_str().unwrap().replace('\'', "'\\''");
        fs::write(&hook, format!("#!/bin/sh\nsleep 30 &\necho $! > '{quoted}'\nexit 0\n")).unwrap();
        fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();

        let control = CallControl::default().deadline(deadline);
        let _scope = CallScope::enter(&control);
        let answer = git_hook_run(GitEnvPolicy::Hook, &repo, &["hook", "run", "pre-commit"], &[]);
        assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
        assert_eq!(CallScope::stopped(), Some(Stop::DeadlinePassed));
        if let Some(pid) = written_pid(&pidfile) {
            assert_child_gone(pid);
            return;
        }
    }
    panic!("the stop came before the hook wrote its child's pid at every deadline");
}

// The hook is a shell script and its process group is Unix-specific.
#[cfg(unix)]
#[test]
fn cancellation_stops_a_running_hook_and_its_child() {
    let tmp = TempDir::new("stop-cancel");
    let repo = tmp.join("repo");
    let pidfile = tmp.join("child.pid");
    init_repo(&repo);
    write_hook(&repo, &pidfile);

    let handle = CancelHandle::new();
    let thread_handle = handle.clone();
    let thread_pidfile: PathBuf = pidfile.clone();
    let canceller = thread::spawn(move || {
        // Generous: nothing stops the hook until it is cancelled, so only a slow machine makes this wait long.
        let pid = wait_for_pid(&thread_pidfile, Duration::from_secs(120));
        thread_handle.cancel();
        pid
    });
    let control = CallControl::default().cancel(&handle);
    let _scope = CallScope::enter(&control);
    let answer = git_hook_run(GitEnvPolicy::Hook, &repo, &["hook", "run", "pre-commit"], &[]);
    let pid = canceller.join().unwrap().expect("hook did not write its child's pid");
    assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
    assert_eq!(CallScope::stopped(), Some(Stop::Cancelled));
    assert_child_gone(pid);
}
