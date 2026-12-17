// codechi:test zut
//! Sparse-index answers against real git.

use crate::git_fixture::git_out;
use crate::test_repo::{add_worktree, git, init_repo, own_config, TempDir};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

fn check(dir: &Path, expected: bool, case: &str) {
    let tags = git_out(dir, &["ls-files", "-t"]);
    let git_answer = tags.lines().any(|line| line.starts_with("S "));
    assert_eq!(git_answer, expected, "git fixture: {case}");
    assert_eq!(GitVcs::default().is_sparse(dir), Ok(expected), "{case}");
    assert_eq!(GitVcs::default().is_sparse(dir), Ok(git_answer), "git comparison: {case}");
}

#[test]
fn is_sparse_answers_index_states() {
    let tmp = TempDir::new("vcs-is-sparse");
    let repo = init_repo(&tmp.join("repo"));
    check(&repo, false, "full copy");
    git(&repo, &["sparse-checkout", "set", "other"]);
    check(&repo, true, "cone copy");
    git(&repo, &["update-index", "--index-version", "4"]);
    check(&repo, true, "index version 4");
    let plain = GitVcs::default().is_sparse(&repo);
    git(&repo, &["config", "core.splitIndex", "true"]);
    git(&repo, &["update-index", "--split-index"]);
    assert_eq!(GitVcs::default().is_sparse(&repo), plain, "split index");
    git(&repo, &["config", "core.splitIndex", "false"]);
    git(&repo, &["update-index", "--no-split-index"]);
    git(&repo, &["sparse-checkout", "disable"]);
    assert!(repo.join(".git/info/sparse-checkout").exists());
    check(&repo, false, "disabled with patterns retained");
    git(&repo, &["sparse-checkout", "set", "--sparse-index", "other"]);
    assert_eq!(git_out(&repo, &["config", "--bool", "index.sparse"]), "true");
    check(&repo, true, "sparse index");

    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    git(&linked, &["sparse-checkout", "set", "other"]);
    check(&linked, true, "linked worktree");

    let sha = tmp.join("sha256");
    std::fs::create_dir_all(&sha).unwrap();
    git(&sha, &["init", "-q", "--object-format=sha256"]);
    own_config(&sha);
    std::fs::write(sha.join("file"), "data").unwrap();
    git(&sha, &["add", "file"]);
    git(&sha, &["update-index", "--skip-worktree", "file"]);
    check(&sha, true, "sha256");

    let empty = tmp.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    git(&empty, &["init", "-q"]);
    assert!(!empty.join(".git/index").exists());
    check(&empty, false, "no index");
}
