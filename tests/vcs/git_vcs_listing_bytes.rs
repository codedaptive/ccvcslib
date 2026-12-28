// codechi:test zit

use std::path::PathBuf;
use ccvcslib::{GitVcs, Vcs};
#[cfg(any(unix, windows))]
use ccvcslib::VcsError;
use crate::git_fixture::commit_all;
#[cfg(any(unix, windows))]
use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, TempDir};

#[cfg(unix)]
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
#[cfg(any(unix, windows))]
use std::{io::Write, path::Path, process::{Command, Stdio}};

#[cfg(any(unix, windows))]
fn index_entry(repo: &Path, mode: &str, id: &str, name: &[u8]) {
    let mut child = Command::new("git").args(["update-index", "-z", "--index-info"])
        .current_dir(repo).env_remove("GIT_DIR").env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE").env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    write!(input, "{mode} {id}\t").unwrap();
    input.write_all(name).unwrap();
    input.write_all(b"\0").unwrap();
    drop(input);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[cfg(windows)]
#[test]
fn files_fails_on_a_non_utf8_index_name_on_windows() {
    let tmp = TempDir::new("listing-index-bytes-windows");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["rm", "-q", "src/deep/sub/leaf.ts"]);
    git(&repo, &["commit", "-q", "-m", "one file"]);
    let blob = git_out(&repo, &["hash-object", "-w", "README.md"]);
    index_entry(&repo, "100644", &blob, b"caf\xe9");
    let result = GitVcs::default().files(&repo);
    assert!(matches!(&result, Err(VcsError::Failed(failure)) if failure.message == "path is not valid UTF-8: caf\\xe9"),
        "expected non-UTF-8 path failure, got {result:?}");
}

#[cfg(windows)]
#[test]
fn nested_repositories_fails_on_a_non_utf8_gitlink_on_windows() {
    let tmp = TempDir::new("listing-gitlink-bytes-windows");
    let repo = init_repo(&tmp.join("repo"));
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    index_entry(&repo, "160000", &head, b"caf\xe9");
    let result = GitVcs::default().nested_repositories(&repo);
    assert!(matches!(&result, Err(VcsError::Failed(failure)) if failure.message == "path is not valid UTF-8: caf\\xe9"),
        "expected non-UTF-8 path failure, got {result:?}");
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
        index_entry(&repo, "100644", &blob, name);
    }
    git(&repo, &["commit", "-q", "-m", "index names"]);
    let files = GitVcs::default().files(&repo).unwrap();
    assert_eq!(path_bytes(&files.tracked), vec![b"README.md".as_slice(), b"a.txt", b"caf\xe9", b"caf\xff", b"src/deep/sub/leaf.ts"]);
}

#[cfg(unix)]
fn files_with_submodules_and_byte_names(on_disk: bool) {
    let tmp = TempDir::new("listing-submodule-bytes");
    let repo = init_repo(&tmp.join("repo"));
    let source = init_repo(&tmp.join("source"));
    for name in ["sub", "inactive"] {
        git(&repo, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", source.to_str().unwrap(), name]);
    }
    let sub = repo.join("sub");
    let out = Command::new("git").args(["rev-parse", "HEAD:README.md"]).current_dir(&sub)
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE").env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let blob = std::str::from_utf8(&out.stdout).unwrap().trim();
    for name in [b"caf\xe9".as_slice(), b"caf\xff"] {
        index_entry(&sub, "100644", blob, name);
    }
    git(&sub, &["commit", "-q", "-m", "submodule index names"]);
    for name in ["deleted.txt", "skip.txt"] {
        std::fs::write(repo.join(name), "tracked").unwrap();
    }
    git(&repo, &["add", ".gitmodules", "sub", "inactive", "deleted.txt", "skip.txt"]);
    for name in [b"caf\xe9".as_slice(), b"caf\xff"] {
        index_entry(&repo, "100644", blob, name);
    }
    git(&repo, &["commit", "-q", "-m", "top index names"]);
    git(&repo, &["submodule", "deinit", "-f", "inactive"]);
    git(&repo, &["update-index", "--skip-worktree", "skip.txt"]);
    for name in ["deleted.txt", "skip.txt"] {
        std::fs::remove_file(repo.join(name)).unwrap();
    }
    if on_disk {
        for dir in [&repo, &sub] {
            for name in [b"caf\xe9".as_slice(), b"caf\xff"] {
                std::fs::write(dir.join(OsStr::from_bytes(name)), "tracked").unwrap();
            }
        }
    }
    std::fs::write(sub.join("untracked-inside.txt"), "untracked").unwrap();
    let files = GitVcs::default().files(&repo).unwrap();
    let mut tracked = path_bytes(&files.tracked);
    tracked.sort_unstable();
    assert_eq!(tracked, vec![
        b".gitmodules".as_slice(), b"README.md", b"caf\xe9", b"caf\xff", b"deleted.txt",
        b"src/deep/sub/leaf.ts", b"sub/README.md", b"sub/caf\xe9", b"sub/caf\xff",
        b"sub/src/deep/sub/leaf.ts",
    ]);
    assert_eq!(path_bytes(&files.nested), vec![b"inactive".as_slice()]);
    assert!(!path_bytes(&files.tracked).iter().chain(path_bytes(&files.untracked).iter())
        .any(|path| path.ends_with(b"untracked-inside.txt")));
}

#[cfg(unix)]
#[test]
fn files_lists_submodules_with_non_utf8_index_names() {
    files_with_submodules_and_byte_names(false);
}

#[cfg(target_os = "linux")]
#[test]
fn files_lists_submodules_with_non_utf8_on_disk_names() {
    files_with_submodules_and_byte_names(true);
}

#[cfg(unix)]
#[test]
fn nested_repositories_preserves_non_utf8_gitlink() {
    let tmp = TempDir::new("listing-gitlink-bytes");
    let repo = init_repo(&tmp.join("repo"));
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    index_entry(&repo, "160000", &head, b"sub\xe9");
    let vcs = GitVcs::default();
    assert_eq!(path_bytes(&vcs.nested_repositories(&repo).unwrap()), vec![b"sub\xe9".as_slice()]);
    assert_eq!(path_bytes(&vcs.files(&repo).unwrap().nested), vec![b"sub\xe9".as_slice()]);
}

#[cfg(unix)]
fn repo_with_submodule(tmp: &TempDir) -> PathBuf {
    let repo = init_repo(&tmp.join("repo")).canonicalize().unwrap();
    let source = init_repo(&tmp.join("source")).canonicalize().unwrap();
    git(&repo, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", source.to_str().unwrap(), "sub"]);
    repo
}

#[cfg(unix)]
#[test]
fn submodule_whose_gitfile_names_a_missing_folder_fails() {
    let tmp = TempDir::new("listing-submodule-missing-gitfile-target");
    let repo = repo_with_submodule(&tmp);
    std::fs::write(repo.join("sub/.git"), format!("gitdir: {}\n", tmp.join("missing").display())).unwrap();
    let vcs = GitVcs::default();
    let results = [vcs.files(&repo).map(|_| ()), vcs.nested_repositories(&repo).map(|_| ())];
    for result in results {
        assert!(matches!(&result, Err(VcsError::Failed(failure)) if failure.message == "submodule not listed: sub"),
            "expected submodule failure, got {result:?}");
    }
}

#[cfg(unix)]
#[test]
fn submodule_whose_git_folder_moved_away_fails() {
    let tmp = TempDir::new("listing-submodule-moved-gitdir");
    let repo = repo_with_submodule(&tmp);
    std::fs::rename(repo.join(".git/modules/sub"), repo.join(".git/modules/sub-moved")).unwrap();
    let vcs = GitVcs::default();
    let results = [vcs.files(&repo).map(|_| ()), vcs.nested_repositories(&repo).map(|_| ())];
    for result in results {
        assert!(matches!(&result, Err(VcsError::Failed(failure)) if failure.message == "submodule not listed: sub"),
            "expected submodule failure, got {result:?}");
    }
}

#[cfg(unix)]
#[test]
fn nested_submodule_whose_git_folder_moved_away_fails() {
    let tmp = TempDir::new("listing-nested-submodule-moved-gitdir");
    let repo = init_repo(&tmp.join("repo")).canonicalize().unwrap();
    let source_a = init_repo(&tmp.join("source-a")).canonicalize().unwrap();
    let source_b = init_repo(&tmp.join("source-b")).canonicalize().unwrap();
    std::fs::write(source_a.join("af.txt"), "a file\n").unwrap();
    git(&source_a, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", source_b.to_str().unwrap(), "b"]);
    commit_all(&source_a, "add a file and nested submodule");
    git(&repo, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", source_a.to_str().unwrap(), "a"]);
    git(&repo, &["-c", "protocol.file.allow=always", "submodule", "update", "--init", "--recursive"]);
    git(&repo, &["commit", "-q", "-m", "add submodule"]);
    let gitfile = std::fs::read_to_string(repo.join("a/b/.git")).unwrap();
    let gitdir = repo.join("a/b").join(gitfile.trim().strip_prefix("gitdir: ").unwrap()).canonicalize().unwrap();
    std::fs::rename(&gitdir, gitdir.with_file_name("b-moved")).unwrap();
    let vcs = GitVcs::default();
    let results = [vcs.files(&repo).map(|_| ()), vcs.nested_repositories(&repo).map(|_| ())];
    for result in results {
        assert!(matches!(&result, Err(VcsError::Failed(failure)) if failure.message == "submodule not listed: a/b"),
            "expected nested submodule failure, got {result:?}");
    }
}

#[cfg(unix)]
#[test]
fn submodule_with_an_empty_index_has_no_entries() {
    let tmp = TempDir::new("listing-submodule-empty-index");
    let repo = repo_with_submodule(&tmp);
    git(&repo.join("sub"), &["rm", "-r", "-q", "--cached", "."]);
    let vcs = GitVcs::default();
    let files = vcs.files(&repo).unwrap();
    assert!(!files.tracked.iter().any(|path| path.starts_with("sub")));
    assert!(!files.nested.contains(&PathBuf::from("sub")));
    assert!(!vcs.nested_repositories(&repo).unwrap().contains(&PathBuf::from("sub")));
}

#[cfg(target_os = "macos")]
#[test]
fn empty_index_submodule_through_a_linked_dir_has_no_entries() {
    let tmp = TempDir::new("listing-submodule-empty-index-linked");
    let repo = repo_with_submodule(&tmp);
    git(&repo.join("sub"), &["rm", "-r", "-q", "--cached", "."]);
    std::os::unix::fs::symlink(repo.parent().unwrap(), tmp.join("linked")).unwrap();
    let linked_repo = tmp.join("linked/repo");
    assert_ne!(linked_repo, linked_repo.canonicalize().unwrap());
    let vcs = GitVcs::default();
    let files = vcs.files(&linked_repo).unwrap();
    assert!(!files.tracked.iter().any(|path| path.starts_with("sub")));
    assert!(!files.nested.contains(&PathBuf::from("sub")));
    assert!(!vcs.nested_repositories(&linked_repo).unwrap().contains(&PathBuf::from("sub")));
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
    let blob = git_out(&repo, &["hash-object", "-w", "README.md"]);
    for name in [b"kept\xe9".as_slice(), b"gone\xe9"] {
        std::fs::write(repo.join(OsStr::from_bytes(name)), "tracked").unwrap();
        index_entry(&repo, "100644", &blob, name);
    }
    git(&repo, &["commit", "-q", "-m", "skip names"]);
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
