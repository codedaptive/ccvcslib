//! Literal tracked-path answers against real git.

use crate::git_fixture::commit_all;
use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{GitVcs, Vcs, VcsError, VcsFailure};

#[test]
fn tracks_path_answers_literal_paths() {
    let tmp = TempDir::new("vcs-tracks-path");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join("ab"), "tracked").unwrap();
    std::fs::write(repo.join("-x"), "tracked").unwrap();
    commit_all(&repo, "more paths");
    std::fs::write(repo.join("untracked"), "untracked").unwrap();
    git(&repo, &["sparse-checkout", "set", "other"]);
    assert!(!repo.join("src/deep/sub/leaf.ts").exists());
    for (path, expected) in [
        ("README.md", true),
        ("src", true),
        ("a", false),
        ("untracked", false),
        ("src/deep/sub/leaf.ts", true),
        ("-x", true),
    ] {
        assert_eq!(GitVcs::default().tracks_path(&repo, path), Ok(expected), "{path:?}");
    }
    for path in ["", "/absolute", "a/", "a//b", ".", "a/./b", "..", "a/../b", "a\0b"] {
        let expected = VcsError::Failed(VcsFailure {
            message: format!("not a usable path: {path:?}"), exit_status: None,
        });
        assert_eq!(GitVcs::default().tracks_path(&tmp.path, path), Err(expected), "{path:?}");
    }
}
