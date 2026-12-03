//! The controlled GitVcs surface against real repositories, hooks and slot locks.
//! `kill(pid, 0)` requires unsafe: it probes whether the hook's child still exists.

#[cfg(unix)]
use crate::test_repo::init_repo;
use crate::test_repo::TempDir;
use ccvcslib::{CallControl, CancelHandle, GitVcs, Stop, Vcs, VcsError};
use std::time::Duration;

#[test]
fn stopped_before_make_repository_runs_nothing() {
    let handle = CancelHandle::new();
    handle.cancel();
    for (name, control, expected) in [
        ("zero deadline", CallControl::default().deadline(Duration::ZERO), Stop::DeadlinePassed),
        ("cancelled", CallControl::default().cancel(&handle), Stop::Cancelled),
    ] {
        let tmp = TempDir::new("under-before");
        let answer = GitVcs::default().under(control).make_repository(&tmp.path);
        assert!(matches!(answer, Err(VcsError::Stopped { stop, ref locks_left }) if stop == expected && locks_left.is_empty()), "{name}: {answer:?}");
        assert!(!tmp.join(".git").exists(), "{name}: git initialized a repository");
    }
}

// Shell hooks and their process groups are Unix-specific.
#[cfg(unix)]
fn wait_for_pid(path: &std::path::Path) -> Option<libc::pid_t> {
    let until = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Ok(pid) = text.trim().parse() { return Some(pid); }
        }
        if std::time::Instant::now() >= until { return None; }
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Signal zero probes the Unix hook child's existence without sending it a signal.
#[cfg(unix)]
fn assert_child_gone(path: &std::path::Path) {
    let pid = wait_for_pid(path).expect("hook did not write its child's pid");
    let until = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        // SAFETY: signal zero only probes the positive pid written by our hook.
        let result = unsafe { libc::kill(pid, 0) };
        if result == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) { return; }
        assert!(std::time::Instant::now() < until, "hook child {pid} still exists");
        std::thread::sleep(Duration::from_millis(20));
    }
}

// The hook is a shell script and its process group is Unix-specific.
#[cfg(unix)]
#[test]
fn cancellation_stops_commit_and_hook_child() {
    use crate::git_fixture::git_out;
    use crate::git_vcs_process_cap::{shell_quote, write_hook};
    use ccvcslib::Revision;

    let tmp = TempDir::new("under-cancel");
    let repo = init_repo(&tmp.join("repo"));
    let pidfile = tmp.join("child.pid");
    write_hook(&repo, &format!("#!/bin/sh\nsleep 30 &\necho $! > {}\nwait\n", shell_quote(&pidfile)));
    let head = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let handle = CancelHandle::new();
    let other = handle.clone();
    let path = pidfile.clone();
    let canceller = std::thread::spawn(move || {
        let pid = wait_for_pid(&path);
        other.cancel();
        pid
    });
    let answer = GitVcs::default().under(CallControl::default().cancel(&handle))
        .commit_with_hooks(&repo, &tree, &[head], "m", None, None);
    assert!(canceller.join().unwrap().is_some(), "hook did not start");
    assert!(matches!(answer, Err(VcsError::Stopped { stop: Stop::Cancelled, .. })), "{answer:?}");
    assert_child_gone(&pidfile);
    let mut dirs = vec![repo.join(".git")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() { dirs.push(entry.path()); }
            else { assert_ne!(entry.path().extension().and_then(|s| s.to_str()), Some("lock"), "{:?}", entry.path()); }
        }
    }
}

// The upload-pack fixture is a Unix shell script.
#[cfg(unix)]
#[test]
fn deadline_stops_remote_refs() {
    use crate::git_vcs_process_cap::shell_quote;
    use crate::test_repo::git;
    use std::os::unix::fs::PermissionsExt;

    let tmp = TempDir::new("under-network");
    let repo = init_repo(&tmp.join("repo"));
    let remote = init_repo(&tmp.join("remote"));
    let script = tmp.join("upload-pack");
    let started = tmp.join("upload-started");
    std::fs::write(&script, format!("#!/bin/sh\ntouch {}\nsleep 30\n", shell_quote(&started))).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    git(&repo, &["remote", "add", "origin", remote.to_str().unwrap()]);
    git(&repo, &["config", "remote.origin.uploadpack", &shell_quote(&script)]);
    let answer = GitVcs::default().under(CallControl::default().deadline(Duration::from_secs(2)))
        .remote_refs(&repo, "origin", &[]);
    assert!(started.exists(), "ls-remote did not run the configured upload-pack");
    assert!(matches!(answer, Err(VcsError::Stopped { stop: Stop::DeadlinePassed, .. })), "{answer:?}");
}

// An isolated Unix child runs the shell hook and allows its slot locks to be checked.
#[cfg(unix)]
#[test]
fn deadline_stops_commit_child_and_frees_slots() {
    use crate::git_vcs_process_cap::{shell_quote, spawn_child, wait_child, write_hook, Children};

    let tmp = TempDir::new("under-deadline");
    let repo = init_repo(&tmp.join("repo"));
    let pidfile = tmp.join("child.pid");
    write_hook(&repo, &format!("#!/bin/sh\nsleep 30 &\necho $! > {}\nwait\n", shell_quote(&pidfile)));
    let mut children = Children(vec![spawn_child(&tmp, &repo, "deadline-commit")]);
    assert!(wait_child(&mut children.0[0]).success(), "controlled commit child failed");
    assert_child_gone(&pidfile);
}

// Slot isolation uses a Unix child process and Unix file permissions.
#[cfg(unix)]
#[test]
fn deadline_stops_wait_for_a_slot() {
    use crate::git_vcs_process_cap::{hold_slots, slot_count, slots, spawn_child, wait_child, Children};
    use std::os::unix::fs::PermissionsExt;

    let tmp = TempDir::new("under-slot-wait");
    let repo = init_repo(&tmp.join("repo"));
    let folder = slots(&tmp.path);
    std::fs::create_dir(&folder).unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    let held = hold_slots(&folder, slot_count());
    let mut children = Children(vec![spawn_child(&tmp, &repo, "deadline-wait")]);
    assert!(wait_child(&mut children.0[0]).success(), "waiting child failed");
    drop(held);
}
