// codechi:test zut
//! Cross-process git slot deadlines and release.

// The shell hook, `kill`, and uid/mode APIs used here are Unix-only.
#![cfg(unix)]

use crate::call_scope::CallScope;
use crate::git_hook_run::git_hook_run;
use crate::stop_test_deadlines::STOP_DEADLINES;
use crate::test_temp_dir::TempDir;
use crate::{CallControl, CancelHandle, GitEnvPolicy, Stop, VcsError};
use std::fs::{self, OpenOptions};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

#[test]
fn deadline_while_all_slots_are_held_starts_no_git() {
    let tmp = TempDir::new("slot-deadline");
    let folder = tmp.join(&format!("ccvcslib-git-slots-{}", fs::metadata(&tmp.path).unwrap().uid()));
    fs::create_dir(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
    let count = std::thread::available_parallelism().map_or(8, |n| n.get().min(8));
    let _held: Vec<_> = (0..count).map(|n| {
        let file = OpenOptions::new().read(true).write(true).create(true).mode(0o600)
            .truncate(false).open(folder.join(format!("slot-{n}"))).unwrap();
        file.try_lock().unwrap();
        file
    }).collect();

    let repo = tmp.join("repo");
    fs::create_dir(&repo).unwrap();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(&repo)
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR").stdin(Stdio::null()).status().unwrap().success());
    let marker = tmp.join("marker");
    let quoted = marker.to_str().unwrap().replace('\'', "'\\''");
    let hook = repo.join(".git/hooks/pre-commit");
    fs::write(&hook, format!("#!/bin/sh\ntouch '{quoted}'\n")).unwrap();
    fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();

    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "take_git_slot_integration::child_deadline_waiting_for_slot", "--test-threads=1"])
        .env("CCVCSLIB_SLOT_DEADLINE_CHILD", "1")
        .env("CCVCSLIB_SLOT_DEADLINE_REPO", &repo)
        .env("CCVCSLIB_SLOT_DEADLINE_MARKER", &marker)
        .env("TMPDIR", &tmp.path)
        .env_remove("CCVCSLIB_GIT_SLOT")
        .spawn().unwrap();
    let until = Instant::now() + Duration::from_secs(120);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= until {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("child timed out waiting for a git slot");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(status.success(), "slot deadline child failed: {status}");
    assert!(!marker.exists(), "hook ran despite all slots being held");
}

#[test]
fn child_deadline_waiting_for_slot() {
    if std::env::var_os("CCVCSLIB_SLOT_DEADLINE_CHILD").is_none() {
        return;
    }
    let repo = PathBuf::from(std::env::var_os("CCVCSLIB_SLOT_DEADLINE_REPO").unwrap());
    let control = CallControl::default().deadline(Duration::from_millis(300));
    let _scope = CallScope::enter(&control);
    let answer = git_hook_run(GitEnvPolicy::Hook, &repo, &["hook", "run", "pre-commit"], &[]);
    assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
    assert_eq!(CallScope::stopped(), Some(Stop::DeadlinePassed));
}

fn slot_count() -> usize {
    std::thread::available_parallelism().map_or(8, |n| n.get().min(8))
}

fn prepare_hook(tmp: &TempDir, end: &str) -> (PathBuf, PathBuf, PathBuf) {
    let folder = tmp.join(&format!("ccvcslib-git-slots-{}", fs::metadata(&tmp.path).unwrap().uid()));
    fs::create_dir(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
    for n in 0..slot_count() {
        OpenOptions::new().read(true).write(true).create_new(true).mode(0o600)
            .open(folder.join(format!("slot-{n}"))).unwrap();
    }
    let repo = tmp.join("repo");
    fs::create_dir(&repo).unwrap();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(&repo)
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR").stdin(Stdio::null()).status().unwrap().success());
    let pidfile = tmp.join("child.pid");
    let quoted = pidfile.to_str().unwrap().replace('\'', "'\\''");
    let hook = repo.join(".git/hooks/pre-commit");
    fs::write(&hook, format!("#!/bin/sh\nsleep 86400 &\necho $! > '{quoted}'\n{end}\n")).unwrap();
    fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
    (folder, repo, pidfile)
}

fn all_slots_free(folder: &Path) -> bool {
    (0..slot_count()).all(|n| {
        let file = OpenOptions::new().read(true).write(true)
            .open(folder.join(format!("slot-{n}"))).unwrap();
        file.try_lock().is_ok()
    })
}

fn held_slots(folder: &Path) -> usize {
    (0..slot_count()).filter(|n| {
        let file = OpenOptions::new().read(true).write(true)
            .open(folder.join(format!("slot-{n}"))).unwrap();
        file.try_lock().is_err()
    }).count()
}

fn hook_pid(pidfile: &Path) -> Option<u32> {
    fs::read_to_string(pidfile).ok()?.trim().parse::<u32>().ok().filter(|pid| *pid > 1)
}

// Ensures a failed assertion cannot leave the hook's sleep or the test child running.
struct HookChild {
    child: Child,
    pidfile: PathBuf,
}

impl HookChild {
    fn wait(&mut self) -> ExitStatus {
        let until = Instant::now() + Duration::from_secs(120);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            assert!(Instant::now() < until, "test child did not exit");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn kill_hook_child(&self) -> bool {
        hook_pid(&self.pidfile).is_some_and(|pid| {
            Command::new("kill").args(["-KILL", &pid.to_string()])
                .stdout(Stdio::null()).stderr(Stdio::null())
                .status().is_ok_and(|status| status.success())
        })
    }
}

impl Drop for HookChild {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.kill_hook_child();
    }
}

fn spawn_slot_child(test: &str, tmp: &TempDir, repo: &Path, pidfile: &Path) -> HookChild {
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--test-threads=1"])
        .env("CCVCSLIB_SLOT_RELEASE_CHILD", "1")
        .env("CCVCSLIB_SLOT_RELEASE_REPO", repo)
        .env("CCVCSLIB_SLOT_RELEASE_PID", pidfile)
        .env("CCVCSLIB_SLOT_RELEASE_FILE", tmp.join("release"))
        .env("TMPDIR", &tmp.path)
        .env_remove("CCVCSLIB_GIT_SLOT")
        .spawn().unwrap();
    HookChild { child, pidfile: pidfile.to_owned() }
}

#[test]
fn an_unarmed_call_frees_its_slot_while_a_hook_child_holds_the_pipe() {
    if std::env::var_os("CCVCSLIB_SLOT_RELEASE_CHILD").is_some() {
        let repo = PathBuf::from(std::env::var_os("CCVCSLIB_SLOT_RELEASE_REPO").unwrap());
        let answer = git_hook_run(GitEnvPolicy::Hook, &repo, &["hook", "run", "pre-commit"], &[]);
        assert!(answer.as_ref().is_ok_and(|output| output.status.success()), "{answer:?}");
        return;
    }
    let tmp = TempDir::new("slot-unarmed-release");
    let (folder, repo, pidfile) = prepare_hook(&tmp, "exit 0");
    let mut child = spawn_slot_child(
        "take_git_slot_integration::an_unarmed_call_frees_its_slot_while_a_hook_child_holds_the_pipe",
        &tmp, &repo, &pidfile,
    );
    let until = Instant::now() + Duration::from_secs(10);
    while hook_pid(&pidfile).is_none() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(hook_pid(&pidfile).is_some(), "hook did not write its child's pid");
    let until = Instant::now() + Duration::from_secs(10);
    let slots_free = loop {
        if all_slots_free(&folder) {
            break true;
        }
        if Instant::now() >= until {
            break false;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(child.kill_hook_child(), "hook child was not alive when the slots were probed");
    fs::remove_file(&pidfile).unwrap();
    let status = child.wait();
    assert!(slots_free, "slots were not all free while the hook child held the pipe");
    assert!(status.success(), "unarmed test child failed: {status}");
}

#[test]
fn an_armed_call_keeps_its_slot_until_its_readers_end() {
    if std::env::var_os("CCVCSLIB_SLOT_RELEASE_CHILD").is_some() {
        let repo = PathBuf::from(std::env::var_os("CCVCSLIB_SLOT_RELEASE_REPO").unwrap());
        let release = PathBuf::from(std::env::var_os("CCVCSLIB_SLOT_RELEASE_FILE").unwrap());
        let handle = CancelHandle::new();
        let control = CallControl::default().cancel(&handle);
        std::thread::spawn(move || {
            while !release.exists() {
                std::thread::sleep(Duration::from_millis(20));
            }
            handle.cancel();
        });
        let _scope = CallScope::enter(&control);
        let answer = git_hook_run(GitEnvPolicy::Hook, &repo, &["hook", "run", "pre-commit"], &[]);
        assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
        assert_eq!(CallScope::stopped(), Some(Stop::Cancelled));
        return;
    }
    let tmp = TempDir::new("slot-armed-readers");
    let git_pidfile = tmp.join("git.pid");
    let quoted = git_pidfile.to_str().unwrap().replace('\'', "'\\''");
    let (folder, repo, pidfile) = prepare_hook(&tmp, &format!("echo $PPID > '{quoted}'\nexit 0"));
    let mut child = spawn_slot_child(
        "take_git_slot_integration::an_armed_call_keeps_its_slot_until_its_readers_end",
        &tmp, &repo, &pidfile,
    );
    let until = Instant::now() + Duration::from_secs(120);
    while (hook_pid(&pidfile).is_none() || hook_pid(&git_pidfile).is_none()) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    let sleep_pid = hook_pid(&pidfile).expect("hook did not write its child's pid");
    let git_pid = hook_pid(&git_pidfile).expect("hook did not write git's pid");
    let alive = |pid: u32| Command::new("kill").args(["-0", &pid.to_string()])
        .stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap().success();
    let until = Instant::now() + Duration::from_secs(120);
    while alive(git_pid) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!alive(git_pid), "git did not exit before the probe");
    assert!(alive(sleep_pid), "hook child did not keep the pipe open");
    let until = Instant::now() + Duration::from_secs(120);
    let held = loop {
        let held = held_slots(&folder);
        if held == 1 || Instant::now() >= until {
            break held;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(held, 1, "armed call did not keep exactly one slot");
    fs::write(tmp.join("release"), b"release").unwrap();
    let status = child.wait();
    assert!(status.success(), "armed test child failed: {status}");
    assert!(all_slots_free(&folder), "a slot remained locked after the stop");
}

#[test]
fn a_stopped_call_frees_its_slot() {
    if std::env::var_os("CCVCSLIB_SLOT_RELEASE_CHILD").is_some() {
        let repo = PathBuf::from(std::env::var_os("CCVCSLIB_SLOT_RELEASE_REPO").unwrap());
        let pidfile = PathBuf::from(std::env::var_os("CCVCSLIB_SLOT_RELEASE_PID").unwrap());
        let tmp = PathBuf::from(std::env::var_os("TMPDIR").unwrap());
        let folder = tmp.join(format!("ccvcslib-git-slots-{}", fs::metadata(&tmp).unwrap().uid()));
        // Read once after each stop: a stop before the hook's `echo` leaves the pid file missing or empty, so the
        // next deadline is tried.
        for deadline in STOP_DEADLINES {
            let control = CallControl::default().deadline(deadline);
            let _scope = CallScope::enter(&control);
            let answer = git_hook_run(GitEnvPolicy::Hook, &repo, &["hook", "run", "pre-commit"], &[]);
            assert!(matches!(answer, Err(VcsError::Unavailable)), "{answer:?}");
            assert_eq!(CallScope::stopped(), Some(Stop::DeadlinePassed));
            if hook_pid(&pidfile).is_some() {
                assert!(all_slots_free(&folder), "a slot remained locked after the stop");
                return;
            }
        }
        panic!("hook did not write its child's pid at any deadline");
    }
    let tmp = TempDir::new("slot-stopped-release");
    let (_, repo, pidfile) = prepare_hook(&tmp, "wait");
    let mut child = spawn_slot_child(
        "take_git_slot_integration::a_stopped_call_frees_its_slot", &tmp, &repo, &pidfile,
    );
    let status = child.wait();
    assert!(status.success(), "stopped test child failed: {status}");
    fs::remove_file(&pidfile).unwrap();
}
