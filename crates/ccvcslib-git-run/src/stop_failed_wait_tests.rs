// codechi:test zit
//! Real processes exercise failed waits; `kill` and `waitpid` require unsafe.
// `sleep`, `sh`, `kill` and `waitpid` are Unix-specific.
#![cfg(unix)]

use crate::call_scope::CallScope;
use crate::git_group::GitGroup;
use crate::stop_failed_wait::stop_failed_wait;
use crate::test_temp_dir::TempDir;
use ccvcslib_data::{CallControl, VcsError, VcsFailure};
use std::fs;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

// If an assertion fails, also stop the grandchild left in the shell child's process group.
struct GroupCleanup(libc::pid_t);

impl Drop for GroupCleanup {
    fn drop(&mut self) {
        // SAFETY: the group was created for this test and the negative pid addresses that group only.
        unsafe { libc::kill(-self.0, libc::SIGKILL) };
    }
}

fn pid_is_gone(pid: libc::pid_t) -> bool {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        // SAFETY: signal zero only probes the pid created by this test.
        if unsafe { libc::kill(pid, 0) } == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn an_unarmed_failed_wait_kills_git() {
    let mut child = Command::new("sleep")
        .arg("30")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let pid = libc::pid_t::try_from(child.id()).unwrap();
    let answer = stop_failed_wait(&mut child, &GitGroup::new(false));
    assert!(matches!(answer, VcsError::Failed(VcsFailure { exit_status: None, .. })));
    assert_eq!(std::os::unix::process::ExitStatusExt::signal(&child.try_wait().unwrap().unwrap()), Some(libc::SIGKILL));
    assert!(pid_is_gone(pid), "sleep {pid} still exists");
}

#[test]
fn an_armed_failed_wait_stops_the_group() {
    let control = CallControl::default().deadline(Duration::from_secs(3600));
    let _scope = CallScope::enter(&control);
    let tmp = TempDir::new("stop-failed-wait");
    let pidfile = tmp.join("child.pid");
    let quoted = pidfile.to_str().unwrap().replace('\'', "'\\''");
    let mut cmd = Command::new("sh");
    cmd.arg("-c")
        .arg(format!("sleep 30 & echo $! > '{quoted}'; exit 0"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut group = GitGroup::new(true);
    group.start(&mut cmd);
    let mut child = cmd.spawn().unwrap();
    let leader = libc::pid_t::try_from(child.id()).unwrap();
    let _cleanup = GroupCleanup(leader);
    group.join(&child);

    let until = Instant::now() + Duration::from_secs(10);
    let grandchild = loop {
        if let Ok(contents) = fs::read_to_string(&pidfile) {
            if let Ok(pid) = contents.trim().parse::<libc::pid_t>() {
                break pid;
            }
        }
        assert!(Instant::now() < until, "shell did not write its child's pid");
        thread::sleep(Duration::from_millis(20));
    };
    let mut status = 0;
    // SAFETY: leader is our child and status is a valid pointer for waitpid to write.
    assert_eq!(unsafe { libc::waitpid(leader, &mut status, 0) }, leader);
    let answer = stop_failed_wait(&mut child, &group);
    assert!(matches!(answer, VcsError::Failed(VcsFailure { exit_status: None, .. })));
    assert!(pid_is_gone(grandchild), "sleep {grandchild} still exists");
}
