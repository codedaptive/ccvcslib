//! `git_stop`: how a stopped call stops its git and waits for it: with every process in the git's group when it
//! has one (the process group it leads on macOS and Linux, its job object on Windows), the git alone otherwise.
//!
//! Uses `unsafe` on macOS and Linux for libc's `kill`, since std can signal only its own child, and only with
//! `SIGKILL`: a group, `SIGTERM` and the probe for a group's end need the call itself. Its ZITs are
//! `git_stop_integration`'s in `src/git_stop_tests.rs` on macOS and Linux, and `git_stop_windows_integration`'s in
//! `src/git_stop_windows_tests.rs` on Windows; on Windows `stage_all_windows_names_index_lock` and
//! `move_refs_windows_names_git_lock` in `tests/vcs/git_vcs_under_locks.rs` also stop a call through it.

use super::git_group::GitGroup;
use std::process::Child;
#[cfg(unix)]
use std::time::{Duration, Instant};

/// How long the git's group has after `SIGTERM` (git removes its own lock files on it) before it is killed, and how
/// long the killed group then has to be gone.
#[cfg(unix)]
const GRACE: Duration = Duration::from_secs(1);

/// How often, within `GRACE`, git's exit and its group's end are looked for.
#[cfg(unix)]
const POLL: Duration = Duration::from_millis(20);

/// Stops `child`, a git started in `group`, and waits for it. On macOS and Linux the git's own process group when it
/// leads one, else the git alone, is sent `SIGTERM`, then `SIGKILL` unless git is reaped and its group is gone within
/// `GRACE`; after a kill, the group is given up to `GRACE` more to be gone. A git already reaped is sent nothing when
/// it leads no group, since its pid may now name another process, or when its group has no member left (a signal 0
/// probe), since an empty group's id may be reused. On Windows the git's job is ended, or the git alone killed when it
/// has no job. Failures to signal or wait are ignored: the call answers that it was stopped
/// either way.
#[cfg(unix)]
pub(crate) fn git_stop(child: &mut Child, group: &GitGroup) {
    // `Child::id` is the `pid_t` std got from the spawn, widened to u32, so this gives it back.
    let leader = group.leader.map(|pid| pid as libc::pid_t);
    // A group can empty between this probe and the signal below, and its id could in principle be reused in that
    // instant; closing that window would need git left unreaped through the stop (`waitid` with `WNOWAIT`), which
    // std's waits do not allow.
    if matches!(child.try_wait(), Ok(Some(_))) && leader.is_none_or(|pid| !signal(-pid, 0)) {
        return;
    }
    let target = leader.map_or(child.id() as libc::pid_t, |pid| -pid);
    signal(target, libc::SIGTERM);
    if ended(child, leader) {
        return;
    }
    signal(target, libc::SIGKILL);
    let _ = child.wait();
    ended(child, leader);
}

#[cfg(windows)]
pub(crate) fn git_stop(child: &mut Child, group: &GitGroup) {
    match &group.job {
        Some(job) => job.end(),
        None => {
            let _ = child.kill();
        }
    }
    let _ = child.wait();
}

/// Whether, within `GRACE`, git is reaped and its group (`leader`, when it leads one) has no process left.
#[cfg(unix)]
fn ended(child: &mut Child, leader: Option<libc::pid_t>) -> bool {
    let until = Instant::now() + GRACE;
    loop {
        let reaped = matches!(child.try_wait(), Ok(Some(_)));
        if reaped && leader.is_none_or(|pid| !signal(-pid, 0)) {
            return true;
        }
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(POLL);
    }
}

/// Sends `signal` to `target` (a pid, or a process group as its negated id); signal 0 only asks whether it exists.
/// True when it was sent.
#[cfg(unix)]
fn signal(target: libc::pid_t, signal: libc::c_int) -> bool {
    // SAFETY: `kill` takes plain integers and touches no memory of this process; `target` is never 0 or -1 (a git's
    // pid, or its group's negated id), so it never signals this process's own group or every process.
    unsafe { libc::kill(target, signal) == 0 }
}
