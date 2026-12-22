// codechi:test zit

use std::fs;
use ccvcslib::{AddedLines, GitVcs, LineRange, Revision, Vcs, VcsError};
use crate::git_fixture::{commit_all, object_present, partial_clone};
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
fn file_bytes_at_revision_takes_a_dash_path_as_it_is() {
    let tmp = TempDir::new("revision-bytes-dash");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir(repo.join("a")).unwrap();
    fs::write(repo.join("-x"), b"top\0\xff").unwrap();
    fs::write(repo.join("a/-y"), b"nested\0\xfe").unwrap();
    let revision = Revision(commit_all(&repo, "dash paths"));
    let cases = [
        (&repo, "-x", Some(b"top\0\xff".to_vec())),
        (&repo.join("a"), "-y", Some(b"nested\0\xfe".to_vec())),
        (&repo, "a/-y", Some(b"nested\0\xfe".to_vec())),
        (&repo, "-nope", None),
    ];
    let failures: Vec<_> = cases.into_iter().filter_map(|(dir, path, expected)| {
        let actual = GitVcs::default().file_bytes_at_revision(dir, &revision, path);
        (actual != Ok(expected.clone())).then_some((dir, path, actual, expected))
    }).collect();
    assert!(failures.is_empty(), "{failures:#?}");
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
