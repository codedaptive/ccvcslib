//! Helpers for the `GitVcs` integration tests: what plain git prints, the oracle the answers are checked against,
//! a commit of everything, and a snapshot of the index to check a read leaves it unchanged.

use std::path::Path;
use std::process::Command;

use crate::test_repo::git;

/// `git <args>` in `cwd`, its stdout trimmed; panics when git fails.
pub fn git_out(cwd: &Path, args: &[&str]) -> String {
    let out = Command::new("git").args(args).current_dir(cwd).output().expect("git runs");
    assert!(out.status.success(), "git {args:?} failed in {}", cwd.display());
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Stages everything in `repo`, commits it as `message`, and returns the new revision id.
pub fn commit_all(repo: &Path, message: &str) -> String {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", message]);
    git_out(repo, &["rev-parse", "HEAD"])
}

/// Sets `README.md`'s mtime to 2000-01-01 (so its stat data no longer matches the index) and returns the index's bytes
/// and mtime.
pub fn stale_file_and_index_snapshot(repo: &Path) -> (Vec<u8>, std::time::SystemTime) {
    let file = std::fs::OpenOptions::new().write(true).open(repo.join("README.md")).unwrap();
    file.set_times(std::fs::FileTimes::new().set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(946684800))).unwrap();
    let index = repo.join(".git/index");
    (std::fs::read(&index).unwrap(), std::fs::metadata(&index).unwrap().modified().unwrap())
}

/// Panics unless the index's bytes and mtime equal the snapshot `stale_file_and_index_snapshot` returned.
pub fn assert_index_unchanged(repo: &Path, before: (Vec<u8>, std::time::SystemTime)) {
    let index = repo.join(".git/index");
    assert!(std::fs::read(&index).unwrap() == before.0, "index bytes changed");
    assert_eq!(std::fs::metadata(&index).unwrap().modified().unwrap(), before.1, "index mtime changed");
}
