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
use std::sync::atomic::AtomicU64;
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
    let status = wait_bounded(&mut child, &GitGroup::new(false), Duration::from_secs(1), Duration::from_secs(60), &AtomicU64::new(0));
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
        &AtomicU64::new(0),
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
    let status = wait_bounded(&mut child, &group, Duration::from_millis(200), Duration::from_secs(60), &AtomicU64::new(0));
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
        &AtomicU64::new(0),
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
        let status = wait_bounded(&mut child, &GitGroup::new(false), Duration::from_secs(5), Duration::from_secs(60), &AtomicU64::new(0));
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
    let status = wait_bounded(&mut child, &GitGroup::new(false), Duration::from_secs(60), Duration::from_secs(60), &AtomicU64::new(0));
    assert!(matches!(status, Err(VcsError::Failed(VcsFailure { exit_status: None, .. }))), "{status:?}");
}

// `sleep` is not a Windows program, so this test is unix-only (spec section 13).
#[cfg(unix)]
#[test]
fn a_stopped_call_ends_the_wait_with_no_status() {
    let control = CallControl::default().deadline(Duration::ZERO);
    let _scope = CallScope::enter(&control);
    let mut child = Command::new("sleep").arg("30").spawn().expect("sleep runs");
    let status = wait_bounded(&mut child, &GitGroup::new(false), Duration::from_secs(60), Duration::from_secs(60), &AtomicU64::new(0));
    assert_eq!(status, Err(VcsError::Unavailable));
    assert_eq!(CallScope::stopped(), Some(Stop::DeadlinePassed));
    assert!(child.try_wait().is_ok_and(|s| s.is_some()), "stopped and reaped");
}

#[cfg(unix)]
#[test]
fn output_keeps_a_quiet_git_alive_past_the_stall_and_silence_stops_it() {
    use crate::shortened_git_bounds::SHORTENED_GIT_BOUNDS;
    use crate::shortened_git_bounds_reset::ShortenedGitBoundsReset;

    let dir = crate::test_temp_dir::TempDir::new("output-counts");
    crate::stop_test_repo::stop_test_repo(&dir.path);
    SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(60)))));
    let _reset = ShortenedGitBoundsReset;
    let control = CallControl::default().deadline(Duration::from_secs(90));
    let _scope = CallScope::enter(&control);
    let reply = crate::git_run_with_input::git_run_with_input(
        &dir.path,
        &[
            "-c",
            "alias.drip=!i=0; while [ $i -lt 15 ]; do echo x; sleep 0.2; i=$((i+1)); done; touch 'dripped'; exec sleep 30",
            "drip",
        ],
        crate::GitEnvPolicy::Lifecycle,
        &[],
        None,
        crate::git_limit::GitLimit::Bounded,
    );
    assert_eq!(reply, crate::git_reply::GitReply::Unavailable);
    assert!(dir.join("dripped").exists());
}

#[cfg(unix)]
mod writer_limits {
    use crate::git_files_as_tree::git_files_as_tree;
    use crate::git_limit::GitLimit;
    use crate::git_reply::GitReply;
    use crate::git_run_with_input::git_run_with_input;
    use crate::git_tree_with_paths::git_tree_with_paths;
    use crate::shortened_git_bounds::SHORTENED_GIT_BOUNDS;
    use crate::shortened_git_bounds_reset::ShortenedGitBoundsReset;
    use crate::stop_test_repo::stop_test_repo;
    use crate::test_temp_dir::TempDir;
    use crate::{GitEnvPolicy, GitVcs, Revision, TreeWithPathsOutcome, Vcs, VcsError};
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    use std::process::{Command, Stdio};
    use std::sync::{atomic::{AtomicUsize, Ordering}, mpsc, Arc};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    struct Feeder {
        stop: mpsc::Sender<()>,
        thread: Option<JoinHandle<()>>,
        opened: Arc<AtomicUsize>,
    }
    impl Drop for Feeder {
        fn drop(&mut self) {
            let _ = self.stop.send(());
            self.thread.take().unwrap().join().unwrap();
        }
    }

    enum Hold {
        First,
        AfterFirst,
        AfterClean,
    }

    fn blocked_repo(hold: Hold) -> (TempDir, Revision, Revision, Feeder) {
        let dir = TempDir::new("writer-limits");
        stop_test_repo(&dir.path);
        let git = |args: &[&str]| {
            let output = Command::new("git").args(args).current_dir(&dir.path).stdin(Stdio::null()).output().unwrap();
            assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
            String::from_utf8(output.stdout).unwrap().trim().to_owned()
        };
        git(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "base",
        ]);
        let base = Revision(git(&["rev-parse", "HEAD"]));
        let tree = Revision(git(&["rev-parse", "HEAD^{tree}"]));
        let marker = dir.join(".git/clean-ran");
        if matches!(hold, Hold::AfterClean) {
            let quoted = marker.to_str().unwrap().replace('\'', "'\\''");
            git(&["config", "filter.hold.clean", &format!(r#"sh -c 'touch "$0"; cat' '{quoted}'"#)]);
            std::fs::write(dir.join(".gitattributes"), "a.txt filter=hold\n").unwrap();
            std::fs::write(dir.join("a.txt"), "known content\n").unwrap();
        }
        let fifo = dir.join(".git/hold-config");
        assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
        writeln!(
            OpenOptions::new().append(true).open(dir.join(".git/config")).unwrap(),
            "\n[include]\n\tpath = hold-config"
        )
        .unwrap();

        let (stop, receiver) = mpsc::channel();
        let opened = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&opened);
        let thread = thread::spawn(move || {
            let until = Instant::now() + Duration::from_secs(90);
            let mut held = false;
            while Instant::now() < until {
                let mut pause = Duration::from_millis(10);
                if let Ok(writer) = OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(&fifo) {
                    let first = seen.fetch_add(1, Ordering::SeqCst) == 0;
                    let wait = match (&hold, first) {
                        (Hold::First, true) => Duration::from_secs(4),
                        (Hold::First, false) => Duration::ZERO,
                        (Hold::AfterFirst, true) => {
                            pause = Duration::from_millis(200);
                            Duration::ZERO
                        }
                        (Hold::AfterFirst, false) => until.saturating_duration_since(Instant::now()),
                        (Hold::AfterClean, _) if !held && marker.exists() => {
                            held = true;
                            Duration::from_secs(4)
                        }
                        (Hold::AfterClean, _) => Duration::ZERO,
                    };
                    if !wait.is_zero() && receiver.recv_timeout(wait).is_ok() {
                        break;
                    }
                    drop(writer);
                }
                if receiver.recv_timeout(pause).is_ok() {
                    break;
                }
            }
        });
        (dir, base, tree, Feeder { stop, thread: Some(thread), opened })
    }

    #[test]
    fn stalled_read_tree_completes_after_the_stall_limit() {
        let (dir, base, tree, feeder) = blocked_repo(Hold::First);
        let _reset = ShortenedGitBoundsReset;
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(60)))));
        let result = git_tree_with_paths(GitEnvPolicy::Lifecycle, &dir.path, &base, &base, &[]);
        assert!(feeder.opened.load(Ordering::SeqCst) > 0, "git did not open the blocked config");
        assert_eq!(result, Ok(TreeWithPathsOutcome::Tree(tree)));
    }

    #[test]
    fn files_as_tree_read_tree_held_past_the_cap_is_unavailable() {
        let (dir, base, _, feeder) = blocked_repo(Hold::AfterFirst);
        let _reset = ShortenedGitBoundsReset;
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(3)))));
        let start = Instant::now();
        let result = git_files_as_tree(GitEnvPolicy::Lifecycle, &dir.path, &base, &[]);
        assert!(feeder.opened.load(Ordering::SeqCst) >= 2, "read-tree did not open the blocked config");
        assert_eq!(result, Err(VcsError::Unavailable));
        assert!(start.elapsed() >= Duration::from_secs(3));
    }

    #[test]
    fn files_as_tree_write_tree_held_past_the_stall_is_stopped_at_the_cap() {
        let (dir, base, _, _feeder) = blocked_repo(Hold::AfterClean);
        let _reset = ShortenedGitBoundsReset;
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(3)))));
        let start = Instant::now();
        let result = git_files_as_tree(GitEnvPolicy::Lifecycle, &dir.path, &base, &[]);
        assert!(dir.join(".git/clean-ran").exists(), "git add did not run the clean filter");
        assert_eq!(result, Err(VcsError::Unavailable));
        assert!(start.elapsed() >= Duration::from_secs(3), "stopped after {:?}", start.elapsed());
    }

    #[test]
    fn files_as_tree_add_held_past_the_total_limit_answers_its_tree() {
        let dir = TempDir::new("files-as-tree-writer-limit");
        stop_test_repo(&dir.path);
        let git = |args: &[&str]| {
            let output = Command::new("git").args(args).current_dir(&dir.path).stdin(Stdio::null()).output().unwrap();
            assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
            String::from_utf8(output.stdout).unwrap().trim().to_owned()
        };
        git(&[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "base",
        ]);
        let base = Revision(git(&["rev-parse", "HEAD"]));
        let marker = dir.join(".git/clean-ran");
        let quoted = marker.to_str().unwrap().replace('\'', "'\\''");
        git(&["config", "filter.hold.clean", &format!(r#"sh -c 'touch "$0"; sleep 3; cat' '{quoted}'"#)]);
        std::fs::write(dir.join(".gitattributes"), "a.txt filter=hold\n").unwrap();
        std::fs::write(dir.join("a.txt"), "known content\n").unwrap();

        let _reset = ShortenedGitBoundsReset;
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(2)))));
        let tree = git_files_as_tree(GitEnvPolicy::Lifecycle, &dir.path, &base, &[]).unwrap();
        assert!(marker.exists(), "git add did not run the clean filter");
        assert_eq!(git(&["ls-tree", "-r", "--name-only", &tree.0]), ".gitattributes\na.txt");
        assert_eq!(
            git(&["rev-parse", &format!("{}:a.txt", tree.0)]),
            git(&["hash-object", "--no-filters", "a.txt"])
        );
    }

    #[test]
    fn stalled_bounded_read_is_stopped() {
        let (dir, _, _, feeder) = blocked_repo(Hold::First);
        let _reset = ShortenedGitBoundsReset;
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(60)))));
        let result = git_run_with_input(
            &dir.path,
            &["rev-parse", "HEAD"],
            GitEnvPolicy::Lifecycle,
            &[],
            None,
            GitLimit::Bounded,
        );
        assert!(feeder.opened.load(Ordering::SeqCst) > 0, "git did not open the blocked config");
        assert_eq!(result, GitReply::Unavailable);
    }

    #[test]
    fn refs_under_answers_past_the_stall_and_is_stopped_at_the_cap() {
        for (name, cap) in [("past_stall", 60), ("past_cap", 3)] {
            let (dir, base, _, feeder) = blocked_repo(Hold::First);
            let _reset = ShortenedGitBoundsReset;
            SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(cap)))));
            let start = Instant::now();
            let result = Vcs::refs_under(&GitVcs { policy: GitEnvPolicy::Lifecycle }, &dir.path, "refs/");
            let elapsed = start.elapsed();
            assert!(feeder.opened.load(Ordering::SeqCst) > 0, "{name}: for-each-ref did not open the blocked config");
            if cap == 60 {
                let refs = result.unwrap_or_else(|error| panic!("{name}: {error:?} after {elapsed:?}"));
                assert_eq!(refs.len(), 1, "{name}: {refs:?}");
                assert!(refs[0].name.starts_with("refs/heads/"), "{name}: {refs:?}");
                assert_eq!(refs[0].id, base, "{name}");
            } else {
                assert_eq!(result, Err(VcsError::Unavailable), "{name}");
                assert!(elapsed >= Duration::from_secs(3), "{name}: stopped after {elapsed:?}");
            }
        }
    }

    #[test]
    fn stalled_writer_is_stopped_at_the_total_limit() {
        let (dir, base, _, feeder) = blocked_repo(Hold::First);
        let _reset = ShortenedGitBoundsReset;
        SHORTENED_GIT_BOUNDS.with(|bounds| bounds.set(Some((Duration::from_secs(1), Duration::from_secs(2)))));
        let result = git_tree_with_paths(GitEnvPolicy::Lifecycle, &dir.path, &base, &base, &[]);
        assert!(feeder.opened.load(Ordering::SeqCst) > 0, "git did not open the blocked config");
        assert_eq!(result, Err(VcsError::Unavailable));
    }
}
