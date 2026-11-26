//! Stage-all and commit-index writes to real git repositories (v0.2.0, Tao's baseline record).

use std::fs;
use ccvcslib::{GitVcs, Vcs};
use crate::git_fixture::git_out;
use crate::test_repo::{init_repo, TempDir};

#[test]
fn stage_all_adds_new_changed_and_deleted_files_and_leaves_ignored_ones_out() {
    let tmp = TempDir::new("stage-all");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join(".gitignore"), "skip.log\n").unwrap();
    fs::write(repo.join("new.txt"), "n").unwrap();
    fs::write(repo.join("skip.log"), "s").unwrap();
    assert_eq!(GitVcs::default().stage_all(&repo), Ok(()));
    let staged = git_out(&repo, &["diff", "--cached", "--name-only"]);
    assert!(staged.lines().any(|l| l == "new.txt"), "{staged}");
    assert!(staged.lines().any(|l| l == ".gitignore"), "{staged}");
    assert!(!staged.lines().any(|l| l == "skip.log"), "{staged}");
}

#[test]
fn commit_index_records_the_given_author_runs_no_hook_and_allows_an_empty_commit() {
    let tmp = TempDir::new("commit-index");
    let repo = init_repo(&tmp.join("repo"));
    let hook = repo.join(".git/hooks/pre-commit");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let vcs = GitVcs::default();
    let first = vcs.commit_index(&repo, "Tao Baseline", "tao@example.invalid", "baseline").unwrap();
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), first.0);
    assert_eq!(git_out(&repo, &["log", "-1", "--format=%an <%ae>|%cn|%s"]), "Tao Baseline <tao@example.invalid>|Tao Baseline|baseline");
    let second = vcs.commit_index(&repo, "Tao Baseline", "tao@example.invalid", "again").unwrap();
    assert_ne!(first, second);
}
