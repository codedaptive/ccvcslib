// codechi:test zit
//! Revision listings and stored bytes from real repositories.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use ccvcslib::RevisionEntryKind::{File, NestedRepository};
use ccvcslib::{GitVcs, Revision, RevisionEntry, RevisionEntryKind, Vcs, VcsError};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn files_at_revision_lists_the_whole_tree_at_each_revision() {
    let tmp = TempDir::new("revision-entries");
    let repo = init_repo(&tmp.join("repo"));
    let old = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("binary"), b"a\0b\n").unwrap();
    fs::write(repo.join("empty"), b"").unwrap();
    #[cfg(unix)]
    {
        fs::write(repo.join("executable"), b"#!/bin/sh\n").unwrap();
        fs::set_permissions(repo.join("executable"), fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::symlink("README.md", repo.join("link")).unwrap();
    }
    init_repo(&repo.join("nested"));
    git(&repo, &["add", "nested"]);
    let new = Revision(commit_all(&repo, "new entries"));
    let entry = |rev: &Revision, kind: RevisionEntryKind, path: &str| {
        RevisionEntry::new(kind, git_out(&repo, &["rev-parse", &format!("{}:{path}", rev.0)]), path)
    };
    let old_entries = vec![entry(&old, File, "README.md").with_size(Some(10)),
        entry(&old, File, "src/deep/sub/leaf.ts").with_size(Some(23))];
    let mut new_entries = vec![entry(&new, File, "README.md").with_size(Some(10)),
        entry(&new, File, "binary").with_size(Some(4)), entry(&new, File, "empty").with_size(Some(0))];
    #[cfg(unix)]
    new_entries.extend([entry(&new, RevisionEntryKind::ExecutableFile, "executable").with_size(Some(10)),
        entry(&new, RevisionEntryKind::Link, "link").with_size(Some(9))]);
    new_entries.extend([entry(&new, NestedRepository, "nested"),
        entry(&new, File, "src/deep/sub/leaf.ts").with_size(Some(23))]);
    for (revision, expected) in [(&old, old_entries), (&new, new_entries)] {
        let actual = GitVcs::default().files_at_revision(&repo.join("src"), revision).unwrap();
        assert_eq!(actual[0].size(), Some(10));
        assert_eq!(actual, expected, "{}", revision.0);
    }
}

#[test]
fn stored_contents_reads_ordered_repeated_binary_objects_and_missing_objects() {
    let tmp = TempDir::new("stored-contents");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("binary"), b"a\0b\nend\n").unwrap();
    commit_all(&repo, "binary");
    let binary = git_out(&repo, &["rev-parse", "HEAD:binary"]);
    let readme = git_out(&repo, &["rev-parse", "HEAD:README.md"]);
    assert_eq!(GitVcs::default().stored_contents(&repo, &[binary.clone(), readme, binary]),
        Ok(vec![b"a\0b\nend\n".to_vec(), b"# fixture\n".to_vec(), b"a\0b\nend\n".to_vec()]));
    assert!(matches!(GitVcs::default().stored_contents(&repo, &["0000000000000000000000000000000000000001".into()]), Err(VcsError::Failed(_))));
}
