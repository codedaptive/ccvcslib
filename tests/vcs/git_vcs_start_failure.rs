// codechi:test zut
//! Section 29: git start failures report their OS error.
//!
//! libc reads and lowers the child process's file limit and checks the effective user ID.

use std::fs::{self, File, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use ccvcslib::{GitVcs, Vcs, VcsError};
use crate::test_repo::{init_repo, TempDir};

#[test]
fn child_with_no_file_descriptors_reports_start_failure() {
    if std::env::var_os("CCVCSLIB_TEST_NOFILE_CHILD").is_none() {
        return;
    }
    let tmp = TempDir::new("start-failure-nofile");
    let repo = init_repo(&tmp.join("repo"));
    let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: limit is a valid writable rlimit, and setrlimit reads the initialized value.
    assert_eq!(unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) }, 0);
    limit.rlim_cur = limit.rlim_cur.min(64);
    assert_eq!(unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) }, 0);
    let mut files = Vec::new();
    let open_error = loop {
        match File::open("/dev/null") {
            Ok(file) => files.push(file),
            Err(error) => break error,
        }
    };
    let answer = GitVcs::default().working_copy_root(&repo);
    drop(files);
    assert_eq!(open_error.raw_os_error(), Some(libc::EMFILE));
    let Err(VcsError::Failed(failure)) = answer else { panic!("expected Failed: {answer:?}") };
    assert_eq!(failure.os_error, Some(libc::EMFILE));
    assert!(failure.message.starts_with("git could not be started:"), "{}", failure.message);
    assert!(failure.message.ends_with("(tried 3 times)"), "{}", failure.message);
    assert_eq!(failure.args, vec!["-c", "diff.autoRefreshIndex=false", "rev-parse", "--show-toplevel"]);
    assert_eq!(failure.exit_status, None);
    assert_eq!(failure.signal, None);
}

#[test]
fn no_file_descriptors_reports_start_failure_in_child() {
    let out = Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "git_vcs_start_failure::child_with_no_file_descriptors_reports_start_failure",
            "--nocapture",
        ])
        .env("CCVCSLIB_TEST_NOFILE_CHILD", "1")
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{stdout}");
}

#[test]
fn inaccessible_folder_reports_start_failure_without_retry() {
    // SAFETY: geteuid takes no arguments and has no preconditions.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let tmp = TempDir::new("start-failure-permissions");
    let folder = tmp.join("inaccessible");
    fs::create_dir(&folder).expect("create folder");
    fs::set_permissions(&folder, Permissions::from_mode(0o000)).expect("remove permissions");
    let answer = GitVcs::default().working_copy_root(&folder);
    fs::set_permissions(&folder, Permissions::from_mode(0o700)).expect("restore permissions");
    let Err(VcsError::Failed(failure)) = answer else { panic!("expected Failed: {answer:?}") };
    assert_eq!(failure.os_error, Some(libc::EACCES));
    assert!(failure.message.starts_with("git could not be started:"), "{}", failure.message);
    assert!(!failure.message.contains("(tried"), "{}", failure.message);
    assert_eq!(failure.args, vec!["-c", "diff.autoRefreshIndex=false", "rev-parse", "--show-toplevel"]);
    assert_eq!(failure.exit_status, None);
    assert_eq!(failure.signal, None);
}
