// codechi:test zit
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ccvcslib::{GitVcs, Revision, Vcs, VcsError};
use crate::git_fixture::{object_present, partial_clone};
use crate::test_repo::{init_repo, TempDir};

fn write_object(repo: &Path, args: &[&str], input: &[u8]) -> String {
    let mut child = Command::new("git").args(args).current_dir(repo)
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE").env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn fixture(repo: &Path) -> Revision {
    let big = write_object(repo, &["hash-object", "-w", "--stdin"], &[b'x'; 300_000]);
    let empty = write_object(repo, &["hash-object", "-w", "--stdin"], b"");
    let link = write_object(repo, &["hash-object", "-w", "--stdin"], b"target.txt");
    let folder = write_object(repo, &["mktree", "-z"], b"");
    let commit = write_object(repo, &["rev-parse", "HEAD"], b"");
    let absent = "1111111111111111111111111111111111111111".to_owned();
    let mut records = Vec::new();
    for (mode, kind, id, name) in [
        ("100644", "blob", &big, b"big".as_slice()),
        ("100644", "blob", &empty, b"empty".as_slice()),
        ("120000", "blob", &link, b"link".as_slice()),
        ("040000", "tree", &folder, b"folder".as_slice()),
        ("160000", "commit", &commit, b"submodule-present".as_slice()),
        ("160000", "commit", &absent, b"submodule-absent".as_slice()),
        ("100644", "blob", &link, b"line\nbreak".as_slice()),
    ] {
        write!(records, "{mode} {kind} {id}\t").unwrap();
        records.extend_from_slice(name);
        records.push(0);
    }
    #[cfg(unix)]
    {
        write!(records, "100644 blob {link}\t").unwrap();
        records.extend_from_slice(b"caf\xe9\0");
    }
    Revision(write_object(repo, &["mktree", "--missing", "-z"], &records))
}

#[test]
fn stored_file_size() {
    let tmp = TempDir::new("stored-file-size");
    let repo = init_repo(&tmp.join("repo"));
    let tree = fixture(&repo);
    let bad_revision = Revision("bad".into());
    #[allow(unused_mut)]
    let mut rows = vec![
        ("file", &tree, PathBuf::from("big"), Some(Ok(Some(300_000)))),
        ("empty file", &tree, PathBuf::from("empty"), Some(Ok(Some(0)))),
        ("link", &tree, PathBuf::from("link"), Some(Ok(Some(10)))),
        ("missing", &tree, PathBuf::from("missing"), Some(Ok(None))),
        ("folder", &tree, PathBuf::from("folder"), Some(Err(VcsError::Failed("not a file".into())))),
        ("present submodule", &tree, PathBuf::from("submodule-present"), Some(Err(VcsError::Failed("not a file".into())))),
        ("absent submodule", &tree, PathBuf::from("submodule-absent"), Some(Err(VcsError::Failed("not a file".into())))),
        ("malformed revision", &bad_revision, PathBuf::from("big"), Some(Err(VcsError::Failed("not a revision id".into())))),
        ("empty path", &tree, PathBuf::new(), None),
        ("newline", &tree, PathBuf::from("line\nbreak"), Some(Ok(Some(10)))),
    ];
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        rows.push(("non-UTF-8", &tree, PathBuf::from(std::ffi::OsString::from_vec(b"caf\xe9".to_vec())), Some(Ok(Some(10)))));
    }
    let vcs = GitVcs::default();
    let mut failed = Vec::new();
    for (name, revision, path, expected) in rows {
        let result = std::panic::catch_unwind(|| {
            let answer = vcs.stored_file_size(&repo, revision, &path);
            match expected {
                Some(expected) => assert_eq!(answer, expected, "{name}"),
                None => assert!(matches!(answer, Err(VcsError::Failed(ref message)) if message.message.starts_with("not a usable tree path")), "{name}: {answer:?}"),
            }
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn stored_file_dot_segments() {
    let tmp = TempDir::new("stored-file-dot-segments");
    let repo = init_repo(&tmp.join("repo"));
    let revision = Revision(write_object(&repo, &["rev-parse", "HEAD"], b""));
    let vcs = GitVcs::default();
    let mut failed = Vec::new();
    for (dir, path, expected) in [
        (repo.join("src"), "../README.md", Err(VcsError::Failed("not a usable tree path: \"../README.md\"".into()))),
        (repo.clone(), "./README.md", Err(VcsError::Failed("not a usable tree path: \"./README.md\"".into()))),
        (repo.clone(), "README.md", Ok(Some(10))),
    ] {
        let result = std::panic::catch_unwind(|| {
            assert_eq!(vcs.stored_file_size(&dir, &revision, Path::new(path)), expected, "{path}");
        });
        if result.is_err() { failed.push(path); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn stored_file_partial_clone() {
    let tmp = TempDir::new("stored-file-partial-clone");
    let (repo, commit, blob) = partial_clone(&tmp.path);
    let revision = Revision(commit);
    let vcs = GitVcs::default();
    let mut failed = Vec::new();
    for (path, expected) in [
        ("README.md", Err(VcsError::Failed("blob not in store".into()))),
        ("nothing-here", Ok(None)),
    ] {
        let result = std::panic::catch_unwind(|| {
            let answer = vcs.stored_file_size(&repo, &revision, Path::new(path));
            assert!(!object_present(&repo, &blob), "{path} fetched the blob");
            assert_eq!(answer, expected, "{path}");
        });
        if result.is_err() { failed.push(path); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn stored_file_long_missing_path() {
    let tmp = TempDir::new("stored-file-long-missing");
    let repo = init_repo(&tmp.join("repo"));
    let tree = fixture(&repo);
    let path = format!("{}f", "d/".repeat(600));
    let vcs = GitVcs::default();
    assert_eq!(vcs.stored_file_size(&repo, &tree, Path::new(&path)), Ok(None));
}
