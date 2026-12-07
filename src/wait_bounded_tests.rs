// Uses `unsafe` for libc's `waitpid`, to reap a child outside std so std's own wait fails, and `kill`, to probe a
// process and to kill a test's process group, which std cannot signal.
#[cfg(unix)]
use crate::call_scope::CallScope;
use crate::git_group::GitGroup;
use crate::wait_bounded::wait_bounded;
#[cfg(unix)]
use crate::{CallControl, Stop, VcsFailure};
use crate::VcsError;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Set for the child `spinning_child` starts: how many milliseconds it spins on the CPU before it exits.
const SPIN_MS: &str = "CCVCSLIB_WAIT_BOUNDED_SPIN_MS";

/// The child's half: runs only inside the child process `spinning_child` starts (a normal run returns at
/// once). It burns CPU without pause, as a git that is slow but working does, then exits 0.
#[test]
fn child_spins_for_the_time_it_is_told() {
    let Some(ms) = std::env::var(SPIN_MS).ok().and_then(|v| v.parse().ok()) else {
        return;
    };
    let started = Instant::now();
    while started.elapsed() < Duration::from_millis(ms) {
        std::hint::spin_loop();
    }
}

/// This test binary, re-run as a child that spins for `ms` and then exits 0.
fn spinning_child(ms: u64) -> Child {
    Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "wait_bounded_integration::child_spins_for_the_time_it_is_told",
            "--test-threads=1",
        ])
        .env(SPIN_MS, ms.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("child runs")
}

#[test]
fn a_child_that_keeps_running_is_waited_for_past_the_stall_bound() {
    // The child needs over two stall bounds of wall time, all of it on the CPU: slow, never stalled. A machine
    // too busy to run it only stretches the wall time; it still shows progress, so it is still waited for.
    // The bound is a second so the child's own start (loading this binary) never reads as a stall.
    let mut child = spinning_child(2500);
    let status = wait_bounded(&mut child, &GitGroup::new(false), Duration::from_secs(1), Duration::from_secs(60));
    assert!(status.as_ref().is_ok_and(|s| s.success()), "{status:?}");
}

// `sleep` is not a Windows program, so this test is unix-only (spec section 13).
#[cfg(unix)]
#[test]
fn a_child_that_makes_no_progress_is_killed_after_the_stall_bound() {
    let mut child = Command::new("sleep").arg("30").spawn().expect("sleep runs");
    let started = Instant::now();
    let status = wait_bounded(
        &mut child,
        &GitGroup::new(false),
        Duration::from_millis(200),
        Duration::from_secs(60),
    );
    assert_eq!(status, Err(VcsError::Unavailable));
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "{:?}",
        started.elapsed()
    );
    assert!(
        child.try_wait().is_ok_and(|s| s.is_some()),
        "killed and reaped"
    );
}

// Unix process groups and pid probes are used here; Windows instead ends a job object.
#[cfg(unix)]
#[test]
fn an_armed_give_up_stops_the_group() {
    use crate::test_temp_dir::TempDir;
    use std::{fs, thread};

    struct GroupCleanup(libc::pid_t);
    impl Drop for GroupCleanup {
        fn drop(&mut self) {
            // SAFETY: this group was created for this test; the negative pid targets only that group.
            unsafe { libc::kill(-self.0, libc::SIGKILL) };
        }
    }

    let control = CallControl::default().deadline(Duration::from_secs(3600));
    let _scope = CallScope::enter(&control);
    let tmp = TempDir::new("wait-bounded-group");
    let pidfile = tmp.join("child.pid");
    let quoted = pidfile.to_str().unwrap().replace('\'', "'\\''");
    let mut cmd = Command::new("sh");
    cmd.arg("-c")
        .arg(format!("sleep 30 & echo $! > '{quoted}'; wait"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut group = GitGroup::new(true);
    group.start(&mut cmd);
    let mut child = cmd.spawn().unwrap();
    let _cleanup = GroupCleanup(libc::pid_t::try_from(child.id()).unwrap());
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
    // SAFETY: signal zero probes the pid of the process just started by the shell.
    assert_eq!(unsafe { libc::kill(grandchild, 0) }, 0, "sleep {grandchild} was not running");
    let status = wait_bounded(&mut child, &group, Duration::from_millis(200), Duration::from_secs(60));
    assert_eq!(status, Err(VcsError::Unavailable));

    let until = Instant::now() + Duration::from_secs(10);
    loop {
        // SAFETY: signal zero only probes the pid created by this test.
        if unsafe { libc::kill(grandchild, 0) } == -1
            && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
        {
            break;
        }
        assert!(Instant::now() < until, "sleep {grandchild} still exists");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_cap_ends_a_child_that_never_stops_working() {
    let mut child = spinning_child(30_000);
    let started = Instant::now();
    let status = wait_bounded(
        &mut child,
        &GitGroup::new(false),
        Duration::from_secs(20),
        Duration::from_millis(300),
    );
    assert_eq!(status, Err(VcsError::Unavailable));
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "{:?}",
        started.elapsed()
    );
}

// `true` and `false` are not Windows programs, so this test is unix-only (spec section 13).
#[cfg(unix)]
#[test]
fn a_child_that_exits_gives_its_status() {
    for (program, success) in [("true", true), ("false", false)] {
        let mut child = Command::new(program).spawn().expect("runs");
        let status = wait_bounded(&mut child, &GitGroup::new(false), Duration::from_secs(5), Duration::from_secs(60));
        assert_eq!(status.map(|s| s.success()), Ok(success), "{program}");
    }
}

// `true` and `libc::waitpid` are Unix-only.
#[cfg(unix)]
#[test]
fn a_failed_wait_answers_failed_with_no_exit_code() {
    let mut child = Command::new("true").spawn().unwrap();
    let mut status = 0;
    // Reap the child outside std so its subsequent wait reports ECHILD.
    // SAFETY: the pid is this test's own unreaped child and status is a valid pointer for waitpid to write.
    assert_eq!(unsafe { libc::waitpid(child.id() as i32, &mut status, 0) }, child.id() as i32);
    let status = wait_bounded(&mut child, &GitGroup::new(false), Duration::from_secs(60), Duration::from_secs(60));
    assert!(matches!(status, Err(VcsError::Failed(VcsFailure { exit_status: None, .. }))), "{status:?}");
}

// `sleep` is not a Windows program, so this test is unix-only (spec section 13).
#[cfg(unix)]
#[test]
fn a_stopped_call_ends_the_wait_with_no_status() {
    let control = CallControl::default().deadline(Duration::ZERO);
    let _scope = CallScope::enter(&control);
    let mut child = Command::new("sleep").arg("30").spawn().expect("sleep runs");
    let status = wait_bounded(&mut child, &GitGroup::new(false), Duration::from_secs(60), Duration::from_secs(60));
    assert_eq!(status, Err(VcsError::Unavailable));
    assert_eq!(CallScope::stopped(), Some(Stop::DeadlinePassed));
    assert!(child.try_wait().is_ok_and(|s| s.is_some()), "stopped and reaped");
}
