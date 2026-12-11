//! Helpers for the `GitVcs` integration tests: what plain git prints, the oracle the answers are checked against,
//! a commit of everything, and a snapshot of the index to check a read leaves it unchanged.
//! The pty fixture uses unsafe libc calls to give the child a controlling terminal.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::test_repo::{git, init_repo};

/// Whether PATH contains ssh-keygen; probing it can hang on Windows.
pub fn ssh_keygen_on_path() -> bool {
    let name = if cfg!(windows) { "ssh-keygen.exe" } else { "ssh-keygen" };
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|entry| entry.join(name).is_file()))
}

/// Generates a passphrase-free SSH signing key.
pub fn generate_key(path: &Path, comment: &str) {
    let status = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", comment, "-f"])
        .arg(path).stdin(Stdio::null()).status().unwrap();
    assert!(status.success(), "ssh-keygen failed");
}

/// Runs a child with a controlling pseudo-terminal, keeping the master open until it exits.
#[cfg(unix)]
#[allow(dead_code)]
pub fn output_with_controlling_terminal(command: &mut Command) -> std::process::Output {
    use std::os::fd::{FromRawFd, AsRawFd};
    use std::os::unix::process::CommandExt;
    let mut master = -1;
    let mut slave = -1;
    // openpty supplies owned descriptors; the child becomes a session leader before acquiring the slave.
    unsafe {
        assert_eq!(libc::openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()), 0);
        let master = std::fs::File::from_raw_fd(master);
        let slave = std::fs::File::from_raw_fd(slave);
        let fd = slave.as_raw_fd();
        command.pre_exec(move || {
            if libc::setsid() == -1 || libc::ioctl(fd, libc::TIOCSCTTY.into(), 0) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
        let output = command.output().unwrap();
        drop((master, slave));
        output
    }
}

/// `git <args>` in `cwd`, its stdout trimmed; panics when git fails.
pub fn git_out(cwd: &Path, args: &[&str]) -> String {
    let out = Command::new("git").args(args).current_dir(cwd).output().expect("git runs");
    assert!(out.status.success(), "git {args:?} failed in {}", cwd.display());
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A blob-filtered clone with no checkout, the commit id, and the absent README blob id.
pub fn partial_clone(dir: &Path) -> (PathBuf, String, String) {
    let source = init_repo(&dir.join("source"));
    git(&source, &["config", "uploadpack.allowFilter", "true"]);
    git(&source, &["config", "uploadpack.allowAnySHA1InWant", "true"]);
    let commit = git_out(&source, &["rev-parse", "HEAD"]);
    let blob = git_out(&source, &["rev-parse", "HEAD:README.md"]);
    let clone = dir.join("clone");
    // A file URL's path is absolute with forward slashes: `file:///tmp/...` on unix, `file:///C:/Users/...` on
    // Windows, where `file://C:\...` is malformed and the lazy fetch from that promisor fails.
    let path = source.to_string_lossy().replace('\\', "/");
    let url = if path.starts_with('/') { format!("file://{path}") } else { format!("file:///{path}") };
    git(dir, &["clone", "-q", "--filter=blob:none", "--no-checkout", &url, clone.to_str().unwrap()]);
    crate::test_repo::own_config(&clone);
    assert!(!object_present(&clone, &blob), "partial clone already has the blob");
    (clone, commit, blob)
}

/// Checks the local object store without fetching from the promisor.
pub fn object_present(repo: &Path, id: &str) -> bool {
    Command::new("git")
        .args(["cat-file", "-e", id])
        .current_dir(repo)
        .env("GIT_NO_LAZY_FETCH", "1")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status().expect("git runs").success()
}

/// Stages everything in `repo`, commits it as `message`, and returns the new revision id.
pub fn commit_all(repo: &Path, message: &str) -> String {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", message]);
    git_out(repo, &["rev-parse", "HEAD"])
}

/// Writes a graft for `commit` with the given parents in the repository's graft file.
pub fn graft_commit(repo: &Path, commit: &str, parents: &[&str]) {
    let path = git_out(repo, &["rev-parse", "--git-path", "info/grafts"]);
    let mut fields = vec![commit];
    fields.extend_from_slice(parents);
    std::fs::write(repo.join(path), format!("{}\n", fields.join(" "))).unwrap();
}

/// Sets `README.md`'s mtime to 2000-01-01 (so its stat data no longer matches the index) and returns the index's bytes
/// and mtime.
pub fn stale_file_and_index_snapshot(repo: &Path) -> (Vec<u8>, std::time::SystemTime) {
    let file = std::fs::OpenOptions::new().write(true).open(repo.join("README.md")).unwrap();
    file.set_times(std::fs::FileTimes::new().set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(946684800))).unwrap();
    let index = repo.join(".git/index");
    (std::fs::read(&index).unwrap(), std::fs::metadata(&index).unwrap().modified().unwrap())
}

/// Panics unless the index's bytes and mtime equal the snapshot `stale_file_and_index_snapshot` returned; the
/// failure message names `label`.
pub fn assert_index_unchanged(repo: &Path, before: (Vec<u8>, std::time::SystemTime), label: &str) {
    let index = repo.join(".git/index");
    assert!(std::fs::read(&index).unwrap() == before.0, "{label}: index bytes changed");
    assert_eq!(std::fs::metadata(&index).unwrap().modified().unwrap(), before.1, "{label}: index mtime changed");
}
