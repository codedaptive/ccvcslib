// codechi:test zit

use std::path::PathBuf;
use ccvcslib::{GitVcs, Vcs};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{git, init_repo, TempDir};

#[cfg(unix)]
use std::{ffi::{OsStr, OsString}, os::unix::ffi::OsStrExt, path::Path, process::Command};

#[cfg(unix)]
fn cacheinfo(repo: &Path, mode: &str, id: &str, name: &[u8]) {
    let mut entry = OsString::from(format!("{mode},{id},"));
    entry.push(OsStr::from_bytes(name));
    let out = Command::new("git").args(["update-index", "--add", "--cacheinfo"]).arg(entry)
        .current_dir(repo).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE").env_remove("GIT_COMMON_DIR").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[cfg(unix)]
fn path_bytes(paths: &[PathBuf]) -> Vec<&[u8]> {
    paths.iter().map(|p| p.as_os_str().as_bytes()).collect()
}

#[cfg(unix)]
#[test]
fn files_preserves_distinct_non_utf8_index_names() {
    let tmp = TempDir::new("listing-index-bytes");
    let repo = init_repo(&tmp.join("repo"));
    let blob = git_out(&repo, &["hash-object", "-w", "README.md"]);
    for name in [b"a.txt".as_slice(), b"caf\xe9", b"caf\xff"] {
        cacheinfo(&repo, "100644", &blob, name);
    }
    git(&repo, &["commit", "-q", "-m", "index names"]);
    let files = GitVcs::default().files(&repo).unwrap();
    assert_eq!(path_bytes(&files.tracked), vec![b"README.md".as_slice(), b"a.txt", b"caf\xe9", b"caf\xff", b"src/deep/sub/leaf.ts"]);
}

#[cfg(unix)]
#[test]
fn nested_repositories_preserves_non_utf8_gitlink() {
    let tmp = TempDir::new("listing-gitlink-bytes");
    let repo = init_repo(&tmp.join("repo"));
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    cacheinfo(&repo, "160000", &head, b"sub\xe9");
    let vcs = GitVcs::default();
    assert_eq!(path_bytes(&vcs.nested_repositories(&repo).unwrap()), vec![b"sub\xe9".as_slice()]);
    assert_eq!(path_bytes(&vcs.files(&repo).unwrap().nested), vec![b"sub\xe9".as_slice()]);
}

#[test]
fn files_preserves_utf8_names() {
    let tmp = TempDir::new("listing-utf8");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["rm", "-q", "-r", "README.md", "src"]);
    for name in ["a.txt", "café.txt"] {
        std::fs::write(repo.join(name), "tracked").unwrap();
    }
    commit_all(&repo, "UTF-8 names");
    std::fs::write(repo.join("naïve.txt"), "untracked").unwrap();
    let files = GitVcs::default().files(&repo).unwrap();
    assert_eq!(files.tracked, vec![PathBuf::from("a.txt"), PathBuf::from("café.txt")]);
    assert_eq!(files.untracked, vec![PathBuf::from("naïve.txt")]);
}

#[cfg(target_os = "linux")]
#[test]
fn files_preserves_non_utf8_untracked_name() {
    let tmp = TempDir::new("listing-untracked-bytes");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join(OsStr::from_bytes(b"new\xfe")), "untracked").unwrap();
    let files = GitVcs::default().files(&repo).unwrap();
    assert_eq!(path_bytes(&files.untracked), vec![b"new\xfe".as_slice()]);
}

#[cfg(target_os = "linux")]
#[test]
fn files_probes_skip_worktree_with_original_bytes() {
    let tmp = TempDir::new("listing-skip-bytes");
    let repo = init_repo(&tmp.join("repo"));
    for name in [b"kept\xe9".as_slice(), b"gone\xe9"] {
        std::fs::write(repo.join(OsStr::from_bytes(name)), "tracked").unwrap();
    }
    commit_all(&repo, "skip names");
    for name in [b"kept\xe9".as_slice(), b"gone\xe9"] {
        let out = Command::new("git").args(["update-index", "--skip-worktree", "--"])
            .arg(OsStr::from_bytes(name)).current_dir(&repo).env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE").env_remove("GIT_COMMON_DIR")
            .output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    std::fs::remove_file(repo.join(OsStr::from_bytes(b"gone\xe9"))).unwrap();
    let files = GitVcs::default().files(&repo).unwrap();
    assert_eq!(path_bytes(&files.tracked), vec![b"README.md".as_slice(), b"kept\xe9", b"src/deep/sub/leaf.ts"]);
}

#[cfg(target_os = "linux")]
#[test]
fn untracked_folders_preserves_non_utf8_and_trailing_slash() {
    let tmp = TempDir::new("listing-untracked-folder-bytes");
    let repo = init_repo(&tmp.join("repo"));
    let folder = repo.join(OsStr::from_bytes(b"dir\xe9"));
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("file"), "untracked").unwrap();
    assert_eq!(path_bytes(&GitVcs::default().untracked_folders(&repo).unwrap()), vec![b"dir\xe9/".as_slice()]);
}

#[cfg(target_os = "linux")]
#[test]
fn ignored_folders_preserves_non_utf8_and_trailing_slash() {
    let tmp = TempDir::new("listing-ignored-folder-bytes");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join(".gitignore"), b"out\xe9/\n").unwrap();
    commit_all(&repo, "ignore folder");
    let folder = repo.join(OsStr::from_bytes(b"out\xe9"));
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("file"), "ignored").unwrap();
    assert_eq!(path_bytes(&GitVcs::default().ignored_folders(&repo).unwrap()), vec![b"out\xe9/".as_slice()]);
}
