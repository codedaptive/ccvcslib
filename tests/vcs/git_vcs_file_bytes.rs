// codechi:test zut
//! Revision bytes and working-tree added lines against real git.

use std::fs;
use ccvcslib::{AddedLines, GitVcs, LineRange, Revision, Vcs, VcsError};
use crate::git_fixture::{assert_index_unchanged, commit_all, git_out, object_present, partial_clone, stale_file_and_index_snapshot};
use crate::test_repo::{init_repo, TempDir};

#[test]
fn file_bytes_at_revision_preserves_bytes_and_resolves_paths_from_the_directory() {
    let tmp = TempDir::new("revision-bytes");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("src/binary"), b"\xff\0x\n").unwrap();
    let revision = Revision(commit_all(&repo, "binary"));
    let dir = repo.join("src");
    for (path, expected) in [("binary", Some(b"\xff\0x\n".to_vec())), ("README.md", None), ("-option", None)] {
        assert_eq!(GitVcs::default().file_bytes_at_revision(&dir, &revision, path), Ok(expected), "{path}");
    }
}

#[test]
fn file_bytes_at_revision_does_not_fetch_missing_blob() {
    let tmp = TempDir::new("revision-bytes-no-lazy-fetch");
    let (repo, commit, blob) = partial_clone(&tmp.path);
    let result = GitVcs::default().file_bytes_at_revision(&repo, &Revision(commit), "README.md");
    assert!(matches!(result, Err(VcsError::Failed(_))), "{result:?}");
    assert!(!object_present(&repo, &blob));
}

#[test]
fn added_lines_reports_ranges_and_limits_paths() {
    let tmp = TempDir::new("added-lines");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("src/edit"), "one\ntwo\nthree\nfour\nfive\n").unwrap();
    fs::write(repo.join("removed"), "one\ntwo\n").unwrap();
    fs::write(repo.join("src/deleted"), "gone\n").unwrap();
    let base = Revision(commit_all(&repo, "base"));
    fs::write(repo.join("src/edit"), "one\nTWO\nthree\nfour\nFIVE\nSIX\n").unwrap();
    fs::write(repo.join("removed"), "one\n").unwrap();
    fs::remove_file(repo.join("src/deleted")).unwrap();
    let edited = AddedLines { path: "src/edit".into(), lines: vec![LineRange { start: 2, end: 3 }, LineRange { start: 5, end: 7 }] };
    let removed = AddedLines { path: "removed".into(), lines: vec![] };
    for (paths, expected) in [(vec![], vec![removed, edited.clone()]), (vec!["edit".into()], vec![edited])] {
        assert_eq!(GitVcs::default().added_lines(&repo.join("src"), &base, &paths), Ok(expected), "{paths:?}");
    }
}

#[test]
fn added_lines_index_unchanged() {
    let tmp = TempDir::new("added-lines-index");
    let repo = init_repo(&tmp.join("repo"));
    let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let before = stale_file_and_index_snapshot(&repo);
    assert_eq!(GitVcs::default().added_lines(&repo, &base, &[]), Ok(vec![]));
    assert_index_unchanged(&repo, before, "added_lines");
}
