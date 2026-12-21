// codechi:test zit

use std::path::Path;
use std::process::Command;

use ccvcslib::{GitVcs, Vcs, VcsError};
use crate::test_repo::TempDir;

fn assert_outside(dir: &Path) {
    for ancestor in dir.ancestors() {
        assert!(!ancestor.join(".git").exists(), "repository ancestor: {}", ancestor.display());
    }
}

#[test]
fn system_version_outside_a_repository() {
    let tmp = TempDir::new("missing-folder-version-outside");
    assert_outside(&tmp.path);
    let output = Command::new("git").arg("version").current_dir(&tmp.path).output().expect("git version runs");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("git version is UTF-8");
    let expected = stdout.trim().strip_prefix("git version ").expect("git version prefix").trim();
    let answer = GitVcs::default().system_version(&tmp.path);
    assert_eq!(answer.expect("system version").found, expected);
}

#[test]
fn child_without_git_answers_unavailable_and_missing_folder_not_a_working_copy() {
    if std::env::var_os("CCVCSLIB_TEST_NO_GIT_CHILD").is_none() {
        return;
    }
    let tmp = TempDir::new("missing-folder-no-git");
    assert_eq!(GitVcs::default().working_copy_root(&tmp.path), Err(VcsError::Unavailable));
    let missing = tmp.join("missing");
    assert_eq!(GitVcs::default().working_copy_root(&missing), Err(VcsError::NotAWorkingCopy));
    assert!(!missing.exists(), "path was created: {}", missing.display());
}

#[test]
fn no_git_on_path_answers_unavailable() {
    let out = Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "git_vcs_missing_folder::child_without_git_answers_unavailable_and_missing_folder_not_a_working_copy",
            "--nocapture",
        ])
        .env("PATH", "")
        .env("CCVCSLIB_TEST_NO_GIT_CHILD", "1")
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{stdout}");
}
