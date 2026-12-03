//! Object-only commits and trailer formatting against real git.

use std::fs;
use std::process::Command;
use ccvcslib::{GitVcs, Person, Revision, Vcs};
use crate::git_fixture::{assert_index_unchanged, commit_all, git_out, stale_file_and_index_snapshot};
use crate::test_repo::{git, init_repo, TempDir};

#[test]
fn write_blob_stores_exact_bytes_without_moving_refs_or_index() {
    let tmp = TempDir::new("write-blob");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["config", "core.autocrlf", "true"]);
    fs::write(repo.join(".gitattributes"), "* text eol=crlf\n").unwrap();
    let refs = git_out(&repo, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let head = git_out(&repo, &["symbolic-ref", "HEAD"]);
    let index = stale_file_and_index_snapshot(&repo);
    let vcs = GitVcs::default();
    let mut failed = Vec::new();
    for (label, bytes) in [
        ("nul", &b"a\0b"[..]),
        ("crlf", &b"one\r\ntwo\r\n"[..]),
        ("no final line feed", &b"no final line feed"[..]),
        ("empty", &b""[..]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let id = vcs.write_blob(&repo, bytes).unwrap();
            assert_eq!(vcs.stored_contents(&repo, std::slice::from_ref(&id.0)).unwrap(), vec![bytes.to_vec()], "{label}");
            assert_eq!(git_out(&repo, &["cat-file", "-t", &id.0]), "blob", "{label}");
            if bytes.is_empty() {
                assert_eq!(id.0, "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391", "{label}");
            }
            assert_eq!(git_out(&repo, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs, "{label}");
            assert_eq!(git_out(&repo, &["symbolic-ref", "HEAD"]), head, "{label}");
            assert_index_unchanged(&repo, index.clone());
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

fn person(name: &str, email: &str) -> Person {
    Person { name: name.into(), email: email.into(), date: "1700000000 +0100".into() }
}

#[test]
fn commit_tree_records_exact_object_without_moving_refs_or_index() {
    let tmp = TempDir::new("commit-tree");
    let repo = init_repo(&tmp.join("repo"));
    let first = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("README.md"), "second\n").unwrap();
    let second = Revision(commit_all(&repo, "second"));
    git(&repo, &["branch", "keep", &first.0]);
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    let refs = git_out(&repo, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let head = git_out(&repo, &["symbolic-ref", "HEAD"]);
    let index = stale_file_and_index_snapshot(&repo);
    let author = person("A Name", "a@example.invalid");
    let committer = person("C Name", "c@example.invalid");
    let id = GitVcs::default().commit_tree(&repo, &tree, &[second.clone(), first.clone()], "exact message", Some(author), Some(committer)).unwrap();
    let out = Command::new("git").args(["cat-file", "commit", &id.0]).current_dir(&repo).output().unwrap();
    assert!(out.status.success());
    let expected = format!("tree {}\nparent {}\nparent {}\nauthor A Name <a@example.invalid> 1700000000 +0100\ncommitter C Name <c@example.invalid> 1700000000 +0100\n\nexact message", tree.0, second.0, first.0);
    assert_eq!(out.stdout, expected.as_bytes());
    assert_eq!(git_out(&repo, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(git_out(&repo, &["symbolic-ref", "HEAD"]), head);
    assert_index_unchanged(&repo, index);
}

#[test]
fn commit_tree_configured_identity_and_signing() {
    let tmp = TempDir::new("commit-tree-identity");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["config", "user.name", "Configured User"]);
    git(&repo, &["config", "user.email", "config@example.invalid"]);
    git(&repo, &["config", "commit.gpgsign", "true"]);
    git(&repo, &["config", "gpg.program", "false"]);
    let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
    for (author, expected) in [
        (Some(person("Given Author", "given@example.invalid")), "Given Author <given@example.invalid>|Configured User <config@example.invalid>"),
        (None, "Configured User <config@example.invalid>|Configured User <config@example.invalid>"),
    ] {
        let id = GitVcs::default().commit_tree(&repo, &tree, &[], "identity", author, None).unwrap();
        assert_eq!(git_out(&repo, &["show", "-s", "--format=%an <%ae>|%cn <%ce>", &id.0]), expected);
    }
}

#[test]
fn commit_tree_round_trips_stored_commit_with_replace_ref() {
    let tmp = TempDir::new("commit-tree-round-trip");
    let repo = init_repo(&tmp.join("repo"));
    let original = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("README.md"), "replacement\n").unwrap();
    let replacement = commit_all(&repo, "replacement");
    let vcs = GitVcs::default();
    for replaced in [false, true] {
        if replaced { git(&repo, &["replace", &original.0, &replacement]); }
        let details = vcs.commit_details(&repo, &original).unwrap();
        let actual = vcs.commit_tree(&repo, &details.tree, &details.parents, &details.message, Some(details.author), Some(details.committer)).unwrap();
        assert_eq!(actual, original, "replace ref: {replaced}");
    }
}

#[test]
fn commit_tree_ignores_inherited_identity() {
    if std::env::var_os("CCVCSLIB_TREE_IDENTITY_CHILD").is_some() {
        let tmp = TempDir::new("tree-identity-child");
        let repo = init_repo(&tmp.join("repo"));
        git(&repo, &["config", "user.name", "Configured User"]);
        git(&repo, &["config", "user.email", "config@example.invalid"]);
        let tree = Revision(git_out(&repo, &["rev-parse", "HEAD^{tree}"]));
        let before = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let given_author = person("Given Author", "given-author@example.invalid");
        let given_committer = person("Given Committer", "given-committer@example.invalid");
        let vcs = GitVcs::default();
        for (author, committer) in [
            (None, None),
            (Some(given_author.clone()), None),
            (None, Some(given_committer.clone())),
        ] {
            let id = vcs.commit_tree(&repo, &tree, &[], "identity", author.clone(), committer.clone()).unwrap();
            let details = vcs.commit_details(&repo, &id).unwrap();
            for (actual, given) in [(details.author, author), (details.committer, committer)] {
                if let Some(given) = given {
                    assert_eq!(actual, given);
                } else {
                    assert_eq!(actual.name, "Configured User");
                    assert_eq!(actual.email, "config@example.invalid");
                    assert!(actual.date.split_whitespace().next().unwrap().parse::<u64>().unwrap() >= before, "{:?}", actual.date);
                }
            }
        }
        return;
    }
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "git_vcs_object_writes::commit_tree_ignores_inherited_identity"])
        .env("CCVCSLIB_TREE_IDENTITY_CHILD", "1")
        .env("GIT_AUTHOR_NAME", "Inherited Author").env("GIT_AUTHOR_EMAIL", "author@caller.invalid")
        .env("GIT_AUTHOR_DATE", "1000000000 +0000")
        .env("GIT_COMMITTER_NAME", "Inherited Committer").env("GIT_COMMITTER_EMAIL", "committer@caller.invalid")
        .env("GIT_COMMITTER_DATE", "1000000000 +0000").output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && stdout.contains("1 passed"), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn message_with_trailers_formats_without_repository_config() {
    let tmp = TempDir::new("write-trailers");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["config", "trailer.where", "start"]);
    let vcs = GitVcs::default();
    let trailers = vec![("First".into(), "one".into()), ("Second".into(), "two".into())];
    for (dir, message, trailers, expected) in [
        (&repo, "subject\n\n---\n\nBody\n", trailers.as_slice(), "subject\n\n---\n\nBody\n\nFirst: one\nSecond: two\n"),
        (&tmp.path, "subject", &[][..], "subject\n\n"),
    ] {
        assert_eq!(vcs.message_with_trailers(dir, message, trailers), Ok(expected.into()), "{message:?}");
    }
}
