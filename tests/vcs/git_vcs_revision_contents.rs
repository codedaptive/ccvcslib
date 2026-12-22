// codechi:test zit

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use ccvcslib::RevisionEntryKind::{File, NestedRepository};
use ccvcslib::{GitVcs, Revision, RevisionEntry, RevisionEntryKind, Vcs};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn files_at_revision_keeps_stored_path_bytes() {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let tmp = TempDir::new("revision-path-bytes");
    let repo = tmp.join("repo");
    fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    let write_object = |args: &[&str], input: &[u8]| {
        let mut child = Command::new("git").args(args).current_dir(&repo)
            .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE").env_remove("GIT_COMMON_DIR")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    let mut records = Vec::new();
    for (name, contents) in [(b"a.txt".as_slice(), "a"), (b"caf\xe9", "coffee"), (b"empty", "")] {
        let id = write_object(&["hash-object", "-w", "--stdin"], contents.as_bytes());
        write!(records, "100644 blob {id}\t").unwrap();
        records.extend_from_slice(name);
        records.push(0);
    }
    let tree = Revision(write_object(&["mktree", "-z"], &records));
    let entries = GitVcs::default().files_at_revision(&repo, &tree).unwrap();
    let names: Vec<_> = entries.iter().map(|e| (e.path_bytes(), e.path.as_str())).collect();
    assert_eq!(names, [(b"a.txt".as_slice(), "a.txt"), (b"caf\xe9", "caf\u{fffd}"), (b"empty", "empty")]);
}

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
        assert_eq!(actual, expected, "{}", revision.0);
    }
}
