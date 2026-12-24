// codechi:test zit
use crate::{git_wait, take_git_slot, ShortenedGitBoundsReset, TempDir, SHORTENED_GIT_BOUNDS};
use ccvcslib_data::VcsError;
use ccvcslib_run_api::GitLimit;
use std::process::Command;
use std::sync::atomic::AtomicU64;
use std::time::Duration;

#[test]
fn child_waits_for_the_named_bound() {
    let Ok(row) = std::env::var("CCVCSLIB_GIT_WAIT_ROW") else {
        return;
    };
    let cwd = std::env::var_os("CCVCSLIB_GIT_WAIT_CWD").expect("child cwd");
    let (program, child_args, git_arg, stall, cap) = match row.as_str() {
        "stall" => ("sleep", vec!["30"], "quiet-row", 1, 60),
        "cap" => ("sh", vec!["-c", "while :; do :; done"], "busy-row", 60, 1),
        _ => panic!("unknown row: {row}"),
    };
    let _reset = ShortenedGitBoundsReset;
    SHORTENED_GIT_BOUNDS.set(Some((Duration::from_secs(stall), Duration::from_secs(cap))));
    let slot = take_git_slot().expect("git slot");
    let mut child = Command::new(program).args(child_args).spawn().expect("child runs");
    let result = git_wait(
        &mut child,
        &slot,
        std::path::Path::new(&cwd),
        &[git_arg],
        GitLimit::Bounded,
        &AtomicU64::new(0),
    );
    assert!(matches!(result, Err(VcsError::Unavailable)), "{row}: {result:?}");
}

#[test]
fn git_wait_notice_names_the_bound_that_fired() {
    let tmp = TempDir::new("git-wait-notice");
    let mut failures = Vec::new();
    for (row, arg, reason) in [
        ("stall", "quiet-row", "stuck for 1 s"),
        ("cap", "busy-row", "running for 1 s"),
    ] {
        let output = Command::new(std::env::current_exe().expect("test binary"))
            .args([
                "--exact",
                "processes::git_wait_integration::child_waits_for_the_named_bound",
                "--test-threads=1",
                "--nocapture",
            ])
            .env("CCVCSLIB_GIT_WAIT_ROW", row)
            .env("CCVCSLIB_GIT_WAIT_CWD", &tmp.path)
            .output()
            .expect("child test runs");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let expected = format!("[ccvcslib] git {arg} in {} was stopped: {reason}.", tmp.path.display());
        if !output.status.success() || !stdout.contains("1 passed") {
            failures.push(format!("{row}: child failed: {stdout}{stderr}"));
        } else if !stderr.lines().any(|line| line == expected) {
            failures.push(format!("{row}: expected {expected:?}, stderr: {stderr:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
