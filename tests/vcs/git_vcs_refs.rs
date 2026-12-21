// codechi:test zit

use std::path::{Path, PathBuf};

use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{GitVcs, RefValue, Revision, Vcs};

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
