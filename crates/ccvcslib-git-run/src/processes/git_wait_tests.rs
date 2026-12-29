// codechi:test zit
use crate::{git_wait, take_git_slot, CallScope, TempDir};
use ccvcslib_data::{CallControl, VcsError};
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
    let (program, child_args, git_arg, control) = match row.as_str() {
        "stall" => (
            "sleep", vec!["30"], "quiet-row",
            CallControl::default().stuck_limit(Duration::from_millis(125)),
        ),
        "cap" => (
            "sh", vec!["-c", "while :; do :; done"], "busy-row",
            CallControl::default().total_limit(Duration::from_millis(250)),
        ),
        _ => panic!("unknown row: {row}"),
    };
    let _scope = CallScope::enter(&control);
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
        ("stall", "quiet-row", "stuck for 0.125 s (setting: CallControl::stuck_limit)"),
        ("cap", "busy-row", "running for 0.25 s (setting: CallControl::total_limit)"),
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
        let expected = format!("[ccvcslib] git {arg} in {} was stopped: {reason}.\n", tmp.path.display());
        if !output.status.success() || !stdout.contains("1 passed") {
            failures.push(format!("{row}: child failed: {stdout}{stderr}"));
        } else if stderr != expected {
            failures.push(format!("{row}: expected {expected:?}, stderr: {stderr:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
