// codechi:test zit
//! `GitVcs::ref_value`, `refs_under` and `is_valid_ref_name` (questions 31-33) against real git: a branch, a
//! symbolic ref, an absent and a corrupt ref, prefixes cut mid-name, an annotated tag left unpeeled, and git's
//! ref-name rules.

use std::path::{Path, PathBuf};

use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{GitVcs, RefValue, Revision, Vcs};

/// A repository with branches `alpha`, `alps` and `beta` at HEAD, the symbolic ref `refs/heads/sym` pointing at
/// `refs/heads/alpha`, and the annotated tag `v1` on HEAD; returns it and HEAD's id.
fn repo_with_refs(tmp: &TempDir) -> (PathBuf, String) {
    let repo = init_repo(&tmp.join("repo"));
    for branch in ["alpha", "alps", "beta"] {
        git(&repo, &["branch", branch]);
    }
    git(&repo, &["symbolic-ref", "refs/heads/sym", "refs/heads/alpha"]);
    git(&repo, &["tag", "-a", "v1", "-m", "release"]);
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    (repo, head)
}

fn value(name: &str, id: &str) -> RefValue {
    RefValue { name: name.into(), id: Revision(id.into()) }
}

fn ref_value(repo: &Path, name: &str) -> Option<String> {
    GitVcs::default().ref_value(repo, name).expect("an answer").map(|id| id.0)
}

#[test]
fn ref_value_answers_a_branch_a_symbolic_refs_target_and_none_for_absent_or_corrupt() {
    let tmp = TempDir::new("vcs-ref-value");
    let (repo, head) = repo_with_refs(&tmp);
    std::fs::write(repo.join(".git/refs/heads/corrupt"), "not an id\n").expect("write");
    let tag_object = git_out(&repo, &["rev-parse", "refs/tags/v1"]);
    assert_ne!(tag_object, head, "the tag is annotated");
    let rows = [
        ("refs/heads/alpha", Some(head.clone())),
        ("refs/heads/sym", Some(head.clone())),
        ("refs/tags/v1", Some(tag_object)),
        ("refs/heads/absent", None),
        ("refs/heads/corrupt", None),
    ];
    for (name, expected) in rows {
        assert_eq!(ref_value(&repo, name), expected, "{name}");
    }
}

#[test]
fn refs_under_lists_names_starting_with_the_prefix_in_gits_order_tags_unpeeled() {
    let tmp = TempDir::new("vcs-refs-under");
    let (repo, head) = repo_with_refs(&tmp);
    let tag_object = git_out(&repo, &["rev-parse", "refs/tags/v1"]);
    let vcs = GitVcs::default();
    let rows = [
        ("refs/heads/al", vec![value("refs/heads/alpha", &head), value("refs/heads/alps", &head)]),
        ("refs/heads/alps", vec![value("refs/heads/alps", &head)]),
        ("refs/tags/", vec![value("refs/tags/v1", &tag_object)]),
        ("refs/nothing/", Vec::new()),
    ];
    for (prefix, expected) in rows {
        assert_eq!(vcs.refs_under(&repo, prefix), Ok(expected), "{prefix}");
    }
}

#[test]
fn refs_under_an_empty_prefix_lists_every_ref() {
    let tmp = TempDir::new("vcs-refs-under-all");
    let (repo, head) = repo_with_refs(&tmp);
    let branch = git_out(&repo, &["symbolic-ref", "HEAD"]);
    let tag_object = git_out(&repo, &["rev-parse", "refs/tags/v1"]);
    let mut expected = vec![
        value("refs/heads/alpha", &head),
        value("refs/heads/alps", &head),
        value("refs/heads/beta", &head),
        value(&branch, &head),
        value("refs/heads/sym", &head),
        value("refs/tags/v1", &tag_object),
    ];
    expected.sort_by(|a, b| a.name.cmp(&b.name));
    assert_eq!(GitVcs::default().refs_under(&repo, ""), Ok(expected));
}

#[test]
fn is_valid_ref_name_follows_gits_ref_name_rules() {
    let tmp = TempDir::new("vcs-ref-name");
    let repo = init_repo(&tmp.join("repo"));
    let rows = [
        ("refs/heads/main", true),
        ("refs/tags/v1.2/rc", true),
        ("refs/heads/a..b", false),
        ("refs/heads/x.lock", false),
        ("refs/heads/with space", false),
        ("refs/heads/end/", false),
        ("refs/heads/a@{b", false),
        ("refs/heads/star*", false),
    ];
    for (name, expected) in rows {
        assert_eq!(GitVcs::default().is_valid_ref_name(&repo, name), Ok(expected), "{name}");
    }
}
