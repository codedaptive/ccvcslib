//! The signing run's bound on a pipe held after git exits (section 27, step 6), against a real git.
//! These integration tests live in src to reach the crate-private signing run and the thread-local shortened bounds.
//! `kill(pid, 0)` requires unsafe: it probes whether the process holding git's pipes still exists.

use crate::call_scope::CallScope;
use crate::git_reply::GitReply;
use crate::git_run_signing::git_run_signing;
use crate::shortened_git_bounds::SHORTENED_GIT_BOUNDS;
use crate::stop_test_repo::stop_test_repo;
use crate::test_temp_dir::TempDir;
use crate::{CallControl, GitEnvPolicy};
use std::path::Path;
use std::time::{Duration, Instant};

/// How long, after the call answers, the sleeper's pid has to appear in its file, and then the sleeper to be gone
/// (reaped by init once its group is stopped).
const GIVE_UP: Duration = Duration::from_secs(10);

struct ResetBounds;
impl Drop for ResetBounds {
    fn drop(&mut self) {
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(None));
    }
}

/// Whether a process has `pid`: false once signal 0 finds none (`ESRCH`).
fn exists(pid: libc::pid_t) -> bool {
    // Signal zero only probes the process; pid was written by the alias's shell in this test.
    let reached = unsafe { libc::kill(pid, 0) == 0 };
    reached || std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

/// Whether process `pid` is gone within `GIVE_UP`, probed every 20 ms.
fn gone(pid: libc::pid_t) -> bool {
    let until = Instant::now() + GIVE_UP;
    while exists(pid) {
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

/// The sleeper's pid once the alias's shell has written it to `pidfile`, probed every 20 ms; None when no pid is
/// there within `GIVE_UP`, since under load the cap can come before the shell writes it.
fn sleeper_pid(pidfile: &Path) -> Option<libc::pid_t> {
    let until = Instant::now() + GIVE_UP;
    loop {
        let pid = std::fs::read_to_string(pidfile).ok().and_then(|text| text.trim().parse().ok());
        if pid.is_some() || Instant::now() >= until {
            return pid;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Runs a git alias whose shell backgrounds `sleep 30`, writing its pid to `pidfile`, and exits at once: git exits 0
/// while the sleeper still holds git's stdout and stderr.
fn run_held(repo: &Path, pidfile: &Path) -> GitReply {
    let quoted = pidfile.to_str().unwrap().replace('\'', "'\\''");
    let alias = format!("alias.hold=!sleep 30 & echo $! > '{quoted}'");
    git_run_signing(repo, &["-c", alias.as_str(), "hold"], GitEnvPolicy::Lifecycle, &[], b"")
}

#[test]
fn a_pipe_held_after_git_exits_ends_at_the_limit_with_its_holder_stopped() {
    // Row: whether the call is armed (a deadline far past the shortened cap).
    for armed in [false, true] {
        let tmp = TempDir::new("signing-held-pipe");
        let repo = tmp.join("repo");
        let pidfile = tmp.join("sleeper.pid");
        stop_test_repo(&repo);
        let _reset = ResetBounds;
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(2)))));
        let control = CallControl::default().deadline(Duration::from_secs(600));
        let _scope = armed.then(|| CallScope::enter(&control));

        let reply = run_held(&repo, &pidfile);

        assert!(matches!(reply, GitReply::Unavailable), "armed {armed}: {reply:?}");
        let Some(pid) = sleeper_pid(&pidfile) else {
            panic!(
                "armed {armed}: no pid in {pidfile:?} {GIVE_UP:?} after the call answered: the alias never wrote \
                 it, so the sleeper cannot be checked"
            );
        };
        assert!(gone(pid), "armed {armed}: sleeper {pid} still exists {GIVE_UP:?} after the call answered");
    }
}
