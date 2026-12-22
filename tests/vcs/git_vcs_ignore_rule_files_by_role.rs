// codechi:test zit
//! Ignore-rule roles in main and linked working copies.

use crate::git_fixture::git_out;
use crate::test_repo::{add_worktree, git, init_repo, TempDir};
use ccvcslib::{GitVcs, IgnoreRole, IgnoreRuleFile, Vcs};

#[test]
fn ignore_rule_files_by_role_answers_in_reading_order() {
    let tmp = TempDir::new("vcs-ignore-roles");
    let repo = init_repo(&tmp.join("repo"));
    let excludes = tmp.join("global-excludes");
    std::fs::write(&excludes, "global-ignored\n").unwrap();
    git(&repo, &["config", "core.excludesFile", excludes.to_str().unwrap()]);
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    // Not canonicalized: the paths are git's text joined to `dir` (spec question 81), and on Windows canonicalize adds
    // a `\\?\` the answer never has; `TempDir` is already canonical.
    let common = repo.join(".git");
    let admin = common.join("worktrees/linked");
    let repository_exclude = common.join("info/exclude");
    std::fs::write(&repository_exclude, "common-ignored\n").unwrap();
    std::fs::write(linked.join("common-ignored"), "ignored\n").unwrap();
    std::fs::write(linked.join("visible"), "visible\n").unwrap();
    let status = git_out(&linked, &["status", "--porcelain", "--untracked-files=all"]);
    assert!(status.lines().any(|line| line == "?? visible"));
    assert!(!status.contains("common-ignored"));
    for (dir, expected) in [
        (&repo, vec![
            IgnoreRuleFile { path: repo.join(".git/info/exclude"), role: IgnoreRole::RepositoryExclude },
            IgnoreRuleFile { path: excludes.clone(), role: IgnoreRole::ExcludesFile },
        ]),
        (&linked, vec![
            IgnoreRuleFile { path: admin.join("info/exclude"), role: IgnoreRole::WorkingCopyExclude },
            IgnoreRuleFile { path: repository_exclude.clone(), role: IgnoreRole::RepositoryExclude },
            IgnoreRuleFile { path: excludes.clone(), role: IgnoreRole::ExcludesFile },
        ]),
    ] {
        assert_eq!(GitVcs::default().ignore_rule_files_by_role(dir), Ok(expected), "{}", dir.display());
    }
}
