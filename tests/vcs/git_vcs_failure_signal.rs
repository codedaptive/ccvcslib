// codechi:test zit
//! Failure details from real git and from requests refused before git runs.
//!
//! The Unix signal test uses libc to send SIGKILL to the identified git child.

use ccvcslib::{GitVcs, Revision, Vcs, VcsError};
use crate::test_repo::{init_repo, TempDir};

#[cfg(unix)]
use std::{
    fmt::Debug,
    fs::{File, OpenOptions},
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{mpsc::{self, Receiver}, Arc, atomic::{AtomicBool, Ordering}},
    thread,
    time::Duration,
};

/// How long the writer open and the question may each take. Generous: a passing run takes seconds, so this bound
/// never decides a passing result; it only turns a hang into a named failure.
#[cfg(unix)]
const HANG: Duration = Duration::from_secs(120);

/// The question thread's answer and its fallback reader on the FIFO.
#[cfg(unix)]
type Answer<T> = (thread::Result<T>, File);

#[cfg(unix)]
fn hold_config(repo: &Path) -> PathBuf {
    let fifo = repo.join(".git/hold-config");
    assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let mut config = OpenOptions::new().append(true).open(repo.join(".git/config")).unwrap();
    writeln!(config, "\n[include]\n\tpath = hold-config").unwrap();
    fifo
}

/// Runs `ask` on a thread and returns the FIFO's writer, opened blocking so git holds on the included config, and
/// the channel that thread sends its answer on. Panics if git answered without holding, or if the writer open waits
/// past `HANG` (neither git nor the answered question opened the FIFO).
#[cfg(unix)]
fn hold_reader<T: Debug + Send + 'static>(
    fifo: &Path,
    ask: impl FnOnce() -> T + Send + 'static,
) -> (File, Receiver<Answer<T>>) {
    let answered = Arc::new(AtomicBool::new(false));
    let thread_answered = Arc::clone(&answered);
    let thread_fifo = fifo.to_owned();
    let (send_answer, question) = mpsc::channel();
    thread::spawn(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask));
        thread_answered.store(true, Ordering::SeqCst);
        // Once the question has answered, open a fallback reader so the blocking writer open returns even if git
        // never opened the FIFO; it is sent, open, even if the question panicked.
        let reader = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(thread_fifo).unwrap();
        let _ = send_answer.send((result, reader));
    });
    // The blocking open runs on its own thread so a FIFO nobody ever reads ends at `HANG` instead of never.
    let (send_writer, opened) = mpsc::channel();
    let writer_fifo = fifo.to_owned();
    thread::spawn(move || { let _ = send_writer.send(OpenOptions::new().write(true).open(writer_fifo)); });
    let Ok(writer) = opened.recv_timeout(HANG) else {
        // A non-blocking reader releases the blocked open, so its thread ends.
        let _release = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(fifo).unwrap();
        panic!("hang: the writer open on {fifo:?} waited {HANG:?}; neither git nor the answered question opened it");
    };
    let writer = writer.unwrap();
    if answered.load(Ordering::SeqCst) {
        let result = wait_answer(question, writer);
        panic!("git answered without holding on the included config: {result:?}");
    }
    (writer, question)
}

/// The question's answer, waited for up to `HANG`, with its panic resumed. The writer is dropped once the answer is
/// in; on a timeout it is dropped first, so git's read of the held config sees EOF, and the hang is named.
#[cfg(unix)]
fn wait_answer<T>(question: Receiver<Answer<T>>, writer: File) -> T {
    let Ok((result, _reader)) = question.recv_timeout(HANG) else {
        drop(writer);
        panic!("hang: the question did not return within {HANG:?}");
    };
    drop(writer);
    result.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

#[cfg(target_os = "linux")]
fn child_in_repo(pid: &str, fifo: &Path) -> bool {
    let repo = fifo.parent().unwrap().parent().unwrap();
    std::fs::read_link(format!("/proc/{pid}/cwd"))
        .and_then(std::fs::canonicalize)
        .ok()
        .zip(std::fs::canonicalize(repo).ok())
        .is_some_and(|(cwd, repo)| cwd == repo)
}

#[cfg(all(unix, not(target_os = "linux")))]
fn child_in_repo(pid: &str, fifo: &Path) -> bool {
    let repo = fifo.parent().unwrap().parent().unwrap();
    let cwd = Command::new("lsof").args(["-a", "-p", pid, "-d", "cwd", "-Fn"]).output().unwrap();
    String::from_utf8(cwd.stdout).unwrap().lines()
        .filter_map(|line| line.strip_prefix('n'))
        .filter_map(|path| std::fs::canonicalize(path).ok())
        .any(|cwd| Some(cwd) == std::fs::canonicalize(repo).ok())
}

#[cfg(unix)]
#[test]
fn stored_contents_reports_an_outside_signal_and_git_args() {
    let tmp = TempDir::new("failure-signal");
    let repo = init_repo(&tmp.join("repo"));
    let fifo = hold_config(&repo);
    let (writer, question) = hold_reader(&fifo, move || {
        GitVcs::default().stored_contents(&repo, &["0000000000000000000000000000000000000000".into()])
    });
    let children = Command::new("pgrep")
        .args(["-P", &std::process::id().to_string(), "-f", "cat-file --batch"])
        .output()
        .unwrap();
    let children = String::from_utf8(children.stdout).unwrap();
    let matches: Vec<_> = children.lines().filter(|pid| child_in_repo(pid, &fifo)).collect();
    assert_eq!(matches.len(), 1, "expected one git child for {fifo:?}; candidates: {children:?}; matches: {matches:?}");
    let pid = matches[0].parse::<i32>().unwrap();
    // SAFETY: pid is the only `cat-file --batch` child of this test process whose cwd is this repository.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGKILL) }, 0);
    let result = wait_answer(question, writer);
    let Err(VcsError::Failed(failure)) = result else { panic!("expected Failed: {result:?}") };
    assert_eq!(failure.signal, Some(9));
    assert_eq!(failure.exit_status, None);
    assert_eq!(failure.args, ["-c", "diff.autoRefreshIndex=false", "cat-file", "--batch"]);
}

#[cfg(unix)]
#[test]
fn commit_details_stopped_at_the_stuck_limit_is_unavailable() {
    let tmp = TempDir::new("failure-stuck");
    let repo = init_repo(&tmp.join("repo"));
    let fifo = hold_config(&repo);
    let (writer, question) = hold_reader(&fifo, move || {
        GitVcs::default().commit_details(&repo, &Revision("0000000000000000000000000000000000000000".into()))
    });
    let result = wait_answer(question, writer);
    assert_eq!(result, Err(VcsError::Unavailable));
}

#[test]
fn first_parent_line_reports_refused_and_exited_git_args() {
    let tmp = TempDir::new("failure-args");
    let repo = init_repo(&tmp.join("repo"));
    let vcs = GitVcs::default();
    let unknown = Revision("0000000000000000000000000000000000000000".into());
    for (name, base, args, status) in [
        ("refused", Revision("not-hex".into()), vec![], None),
        ("exit 128", unknown.clone(), vec![
            "-c", "diff.autoRefreshIndex=false", "rev-list", "--first-parent", "--reverse", "--end-of-options",
            "0000000000000000000000000000000000000000", "^0000000000000000000000000000000000000000",
        ], Some(128)),
    ] {
        let result = vcs.first_parent_line(&repo, &base, &unknown);
        let Err(VcsError::Failed(failure)) = result else { panic!("{name}: expected Failed: {result:?}") };
        assert_eq!(failure.args, args, "{name}");
        assert_eq!(failure.exit_status, status, "{name}");
        assert_eq!(failure.signal, None, "{name}");
    }
}

#[test]
fn remote_refs_masks_url_credentials_in_failure() {
    let tmp = TempDir::new("failure-remote");
    let repo = init_repo(&tmp.join("repo"));
    for (name, url, secrets) in [
        ("ordinary password", "https://user:secret@127.0.0.1:1/x.git", ["secret", "secret@"]),
        ("slash in password", "https://user:pa/ss@127.0.0.1:1/x.git", ["pa/ss", "ss@"]),
    ] {
        let err = GitVcs::default().remote_refs(&repo, url, &[]).unwrap_err();
        for secret in secrets {
            assert!(!format!("{err:?}").contains(secret), "{name}: debug contains {secret}");
            assert!(!err.to_string().contains(secret), "{name}: display contains {secret}");
        }
        let VcsError::Failed(failure) = err else { panic!("{name}: expected Failed: {err:?}") };
        assert_eq!(
            failure.args,
            ["-c", "diff.autoRefreshIndex=false", "ls-remote", "--end-of-options", "https://***@127.0.0.1:1/x.git"],
            "{name}"
        );
        assert!(!format!("{:?}", failure.args).contains("pa/ss"), "{name}");
        assert!(!format!("{:?}", failure.args).contains("ss@"), "{name}");
    }
}
