// codechi:test zit

use std::path::PathBuf;

use crate::git_fixture::git_out;
use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{GitVcs, RefValue, Revision, Vcs};

fn with_remote(tmp: &TempDir) -> (PathBuf, String, String, String) {
    let repo = init_repo(&tmp.join("repo"));
    let bare = tmp.join("remote.git");
    std::fs::create_dir_all(&bare).expect("mkdir");
    git(&bare, &["init", "-q", "--bare"]);
    crate::test_repo::own_config(&bare);
    let bare = bare.to_str().expect("utf-8 path").to_string();
    git(&repo, &["remote", "add", "origin", &bare]);
    git(&repo, &["branch", "alpha"]);
    git(&repo, &["tag", "-a", "v1", "-m", "release"]);
    git(&repo, &["push", "-q", "origin", "alpha", "v1"]);
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    let tag = git_out(&repo, &["rev-parse", "refs/tags/v1"]);
    (repo, bare, head, tag)
}

fn value(name: &str, id: &str) -> RefValue {
    RefValue { name: name.into(), id: Revision(id.into()) }
}

#[test]
fn remote_refs_lists_the_refs_matching_the_patterns_tags_unpeeled() {
    let tmp = TempDir::new("vcs-remote-refs");
    let (repo, _, head, tag) = with_remote(&tmp);
    assert_ne!(tag, head, "the tag is annotated");
    let vcs = GitVcs::default();
    let rows: Vec<(Vec<&str>, Vec<RefValue>)> = vec![
        (vec!["refs/heads/alpha"], vec![value("refs/heads/alpha", &head)]),
        (vec!["refs/tags/v1"], vec![value("refs/tags/v1", &tag)]),
        (vec!["refs/heads/alpha", "refs/tags/v1"], vec![value("refs/heads/alpha", &head), value("refs/tags/v1", &tag)]),
        (vec!["refs/heads/none"], Vec::new()),
    ];
    for (patterns, expected) in rows {
        let patterns: Vec<String> = patterns.into_iter().map(String::from).collect();
        assert_eq!(vcs.remote_refs(&repo, "origin", &patterns), Ok(expected), "{patterns:?}");
    }
}

#[test]
fn remote_push_urls_answers_the_url_the_push_urls_in_order_or_the_remotes_own_name() {
    let tmp = TempDir::new("vcs-push-urls");
    let (repo, bare, _, _) = with_remote(&tmp);
    git(&repo, &["remote", "add", "mirror", "https://example.invalid/fetch.git"]);
    git(&repo, &["config", "--add", "remote.mirror.pushurl", "ssh://example.invalid/b.git"]);
    git(&repo, &["config", "--add", "remote.mirror.pushurl", "ssh://example.invalid/a.git"]);
    git(&repo, &["config", "remote.nourl.fetch", "+refs/heads/*:refs/remotes/nourl/*"]);
    let rows = [
        ("origin", vec![bare.clone()]),
        ("mirror", vec!["ssh://example.invalid/b.git".to_string(), "ssh://example.invalid/a.git".to_string()]),
        ("nourl", vec!["nourl".to_string()]),
    ];
    for (remote, expected) in rows {
        assert_eq!(GitVcs::default().remote_push_urls(&repo, remote), Ok(expected), "{remote}");
    }
}
