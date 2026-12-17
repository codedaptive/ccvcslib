// codechi:test zut
//! The controlled GitVcs surface against real repositories, hooks and slot locks.
//! `kill(pid, 0)` requires unsafe: it probes whether the hook's child still exists.

#[cfg(unix)]
use crate::test_repo::init_repo;
use crate::test_repo::TempDir;
use ccvcslib::{CallControl, CancelHandle, GitVcs, Stop, Vcs, VcsError};
use std::time::Duration;
#[cfg(unix)]
use std::time::Instant;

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
        assert!(
            matches!(
                answer,
                Err(VcsError::Stopped { stop, ref locks_left }) if stop == expected && locks_left.is_empty()
            ),
            "{name}: {answer:?}"
        );
        assert!(!tmp.join(".git").exists(), "{name}: git initialized a repository");
    }
}

/// How long the hook's child may take to be gone after the stop. Even after the longest deadline the give-up comes
/// before the hook's `sleep 30` ends, so a stop that kills nothing fails instead of outliving the child.
#[cfg(unix)]
const GRACE: Duration = Duration::from_secs(10);

/// The deadlines tried in turn, short to long, until one stops the call after the process it waits on is running
/// (the commit's hook child, or ls-remote's upload-pack).
#[cfg(unix)]
const DEADLINES: [Duration; 4] =
    [Duration::from_millis(300), Duration::from_secs(1), Duration::from_secs(3), Duration::from_secs(10)];

/// The pid the hook wrote, once it has; None at `until` or once `ended` says the call is over. The shell's `>` creates
/// the file before `echo` writes the pid, so an empty file is not yet a pid.
#[cfg(unix)]
fn wait_for_pid(path: &std::path::Path, until: Instant, mut ended: impl FnMut() -> bool) -> Option<libc::pid_t> {
    loop {
        if let Some(pid) = std::fs::read_to_string(path).ok().and_then(|text| text.trim().parse().ok()) {
            return Some(pid);
        }
        if ended() || Instant::now() >= until { return None; }
        std::thread::sleep(Duration::from_millis(20));
    }
}

// Signal zero probes the Unix hook child's existence without sending it a signal.
#[cfg(unix)]
fn alive(pid: libc::pid_t) -> bool {
    // SAFETY: signal zero only probes the positive pid written by our hook.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// Whether the hook's child is gone by `until`.
#[cfg(unix)]
fn gone_by(pid: libc::pid_t, until: Instant) -> bool {
    loop {
        if !alive(pid) && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) { return true; }
        if Instant::now() >= until { return false; }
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
    // The give-up runs from the cancel while the call may still be running, so a cancel that stops nothing fails
    // rather than letting the call wait out the hook's sleep before the child is probed.
    let canceller = std::thread::spawn(move || {
        // Generous: nothing stops the hook until it is cancelled, so only a slow machine makes this wait long.
        let pid = wait_for_pid(&path, Instant::now() + Duration::from_secs(120), || false);
        let was_alive = pid.is_some_and(alive);
        other.cancel();
        (pid, was_alive, pid.map(|pid| gone_by(pid, Instant::now() + GRACE)))
    });
    let answer = GitVcs::default().under(CallControl::default().cancel(&handle))
        .commit_with_hooks(&repo, &tree, &[head], "m", None, None);
    let (pid, was_alive, gone) = canceller.join().unwrap();
    let pid = pid.expect("hook did not write its child's pid");
    assert!(was_alive, "hook child {pid} was not alive before the cancel");
    assert!(matches!(answer, Err(VcsError::Stopped { stop: Stop::Cancelled, .. })), "{answer:?}");
    assert_eq!(gone, Some(true), "hook child {pid} still exists {GRACE:?} after the cancel");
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

    for deadline in DEADLINES {
        let tmp = TempDir::new("under-network");
        let repo = init_repo(&tmp.join("repo"));
        let remote = init_repo(&tmp.join("remote"));
        let script = tmp.join("upload-pack");
        let started = tmp.join("upload-started");
        // The shell holds git's stdout pipe open while `cat` waits on git's stdin, which stays open until git is
        // stopped: the remote never answers and never ends on its own. `exec` would close that pipe and git would
        // see the remote hang up instead.
        std::fs::write(&script, format!("#!/bin/sh\ntouch {}\ncat >/dev/null\n", shell_quote(&started))).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        git(&repo, &["remote", "add", "origin", remote.to_str().unwrap()]);
        git(&repo, &["config", "remote.origin.uploadpack", &shell_quote(&script)]);
        let (send, answered) = std::sync::mpsc::channel();
        let asked = repo.clone();
        std::thread::spawn(move || {
            let _ = send.send(GitVcs::default().under(CallControl::default().deadline(deadline))
                .remote_refs(&asked, "origin", &[]));
        });
        // The upload-pack never answers, so a deadline that does not stop the call would hang the suite. The bound
        // is far past the deadline and GRACE, so it never decides a passing result; it only names the hang.
        let Ok(answer) = answered.recv_timeout(deadline + GRACE + Duration::from_secs(120)) else {
            panic!("{deadline:?}: remote_refs did not stop at its deadline");
        };
        assert!(
            matches!(answer, Err(VcsError::Stopped { stop: Stop::DeadlinePassed, .. })),
            "{deadline:?}: {answer:?}"
        );
        if started.exists() { return; }
    }
    panic!("at every deadline the stop came before ls-remote ran the upload-pack");
}

// An isolated Unix child runs the shell hook and allows its slot locks to be checked.
#[cfg(unix)]
#[test]
fn deadline_stops_commit_child_and_frees_slots() {
    use crate::git_vcs_process_cap::{shell_quote, spawn_child, wait_child, write_hook, Children};

    for deadline in DEADLINES {
        let tmp = TempDir::new("under-deadline");
        let repo = init_repo(&tmp.join("repo"));
        let pidfile = tmp.join("child.pid");
        write_hook(&repo, &format!("#!/bin/sh\nsleep 30 &\necho $! > {}\nwait\n", shell_quote(&pidfile)));
        std::fs::write(tmp.join("deadline-ms"), deadline.as_millis().to_string()).unwrap();
        let mut children = Children(vec![spawn_child(&tmp, &repo, "deadline-commit")]);
        let child = &mut children.0[0];
        // The child ends by itself once its deadline stops the call, so this bound only catches a hung child.
        let pid = wait_for_pid(&pidfile, Instant::now() + Duration::from_secs(120), || {
            child.try_wait().unwrap().is_some()
        });
        // The call began before its hook wrote the pid, so the stop comes at most `deadline` after the pid was read.
        let stop = Instant::now() + deadline;
        let running = pid.filter(|&pid| alive(pid));
        let gone = running.map(|pid| gone_by(pid, stop + GRACE));
        assert!(wait_child(child).success(), "controlled commit child failed");
        if let Some(pid) = running {
            assert_eq!(gone, Some(true), "hook child {pid} still exists {GRACE:?} after the stop");
            return;
        }
    }
    panic!("at every deadline the stop came before the hook's child was seen running");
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
