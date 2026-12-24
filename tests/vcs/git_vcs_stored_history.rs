// codechi:test zit
//! Questions 1–30's history reads ignore replace refs and grafts; question 51 and question 74's hooks see
//! replacements.

use std::fs;
use std::path::PathBuf;
use ccvcslib::{ChangesSince, GitVcs, Listing, Revision, Vcs};
use crate::git_fixture::{commit_all, git_out, graft_commit};
use crate::test_repo::{git, init_repo, TempDir};

struct History {
    _tmp: TempDir,
    repo: PathBuf,
    parent: Revision,
    tip: Revision,
}

fn history(mode: &str) -> History {
    let tmp = TempDir::new("stored-history");
    let repo = init_repo(&tmp.join("repo"));
    let parent = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("README.md"), "child contents\n").unwrap();
    fs::write(repo.join("new"), "new\n").unwrap();
    let tip = Revision(commit_all(&repo, "child"));
    match mode {
        "replace" => git(&repo, &["replace", &tip.0, &parent.0]),
        "graft" => graft_commit(&repo, &tip.0, &[]),
        _ => unreachable!(),
    }
    History { _tmp: tmp, repo, parent, tip }
}

// Tree-only questions use only a replace row: grafts change parents, never trees, so a graft row could not fail.
fn history_rows(check: impl Fn(&str, &History) + std::panic::RefUnwindSafe) {
    let mut failed = Vec::new();
    for mode in ["replace", "graft"] {
        if std::panic::catch_unwind(|| check(mode, &history(mode))).is_err() { failed.push(mode); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn resolve_revision_reads_stored_parent() {
    history_rows(|mode, h| {
        assert_eq!(GitVcs::default().resolve_revision(&h.repo, "HEAD~1"), Ok(Some(h.parent.clone())), "{mode}");
    });
}

#[test]
fn changed_between_reads_stored_trees() {
    let h = history("replace");
    let paths = GitVcs::default().changed_between(&h.repo, &h.parent, &h.tip).unwrap();
    assert_eq!(paths.iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["README.md", "new"]);
}

#[test]
fn changes_reads_stored_history() {
    let mut failed = Vec::new();
    for mode in ["replace", "graft"] {
        for last in [false, true] {
            if mode == "graft" && !last { continue; }
            let result = std::panic::catch_unwind(|| {
                let h = history(mode);
                let since = if last { ChangesSince::LastRevision } else { ChangesSince::Revision(h.tip.clone()) };
                let result = GitVcs::default().changes(&h.repo, &since).unwrap();
                let paths = result.map(|changes| changes.paths.into_iter().map(|p| p.path).collect::<Vec<_>>());
                let expected = if last { vec!["README.md".into(), "new".into()] } else { vec![] };
                assert_eq!(paths, Some(expected), "{mode} {since:?}");
            });
            if result.is_err() { failed.push((mode, last)); }
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn dirty_paths_reads_stored_tree() {
    let h = history("replace");
    assert_eq!(GitVcs::default().dirty_paths(&h.repo), Ok(vec![]));
}

#[test]
fn tracked_changes_reads_stored_tree() {
    let h = history("replace");
    assert_eq!(GitVcs::default().tracked_changes(&h.repo), Ok(false));
}

#[test]
fn revision_distance_reads_stored_parents() {
    history_rows(|mode, h| {
        assert_eq!(GitVcs::default().revision_distance(&h.repo, &h.parent, &h.tip), Ok(1), "{mode}");
    });
}

#[test]
fn common_ancestor_reads_stored_parents() {
    history_rows(|mode, h| {
        assert_eq!(GitVcs::default().common_ancestor(&h.repo, &h.parent.0), Ok(Some(h.parent.clone())), "{mode}");
    });
}

#[test]
fn uncommitted_paths_reads_stored_tree() {
    let h = history("replace");
    assert_eq!(GitVcs::default().uncommitted_paths(&h.repo), Ok(vec![]));
}

#[test]
fn file_at_revision_reads_stored_tree() {
    let h = history("replace");
    assert_eq!(GitVcs::default().file_at_revision(&h.repo, &h.tip, "README.md"),
        Ok(Some("child contents\n".into())));
}

#[test]
fn files_at_revision_reads_stored_tree() {
    let h = history("replace");
    let entries = GitVcs::default().files_at_revision(&h.repo, &h.tip).unwrap();
    assert_eq!(entries.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(),
        ["README.md", "new", "src/deep/sub/leaf.ts"]);
}

#[test]
fn file_bytes_at_revision_reads_stored_tree() {
    let h = history("replace");
    assert_eq!(GitVcs::default().file_bytes_at_revision(&h.repo, &h.tip, "README.md"),
        Ok(Some(b"child contents\n".to_vec())));
}

#[test]
fn added_lines_reads_stored_tree() {
    let h = history("replace");
    assert_eq!(GitVcs::default().added_lines(&h.repo, &h.tip, &["README.md".into()]), Ok(vec![]));
}

#[test]
fn uncommitted_diff_reads_stored_tree() {
    let h = history("replace");
    assert_eq!(GitVcs::default().uncommitted_diff(&h.repo), Ok(vec![]));
}

#[test]
fn listing_size_sees_replacement() {
    let tmp = TempDir::new("listing-replacement");
    let repo = init_repo(&tmp.join("repo"));
    let base = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    fs::write(repo.join("README.md"), "original\n").unwrap();
    let tip = Revision(commit_all(&repo, "original message"));
    git(&repo, &["checkout", "-q", "--detach", &base.0]);
    fs::write(repo.join("README.md"), "replacement text\n").unwrap();
    let replacement = commit_all(&repo, "replacement message");
    git(&repo, &["replace", &tip.0, &replacement]);
    let range = format!("{}..{}", base.0, tip.0);
    let plain = std::process::Command::new("git").current_dir(&repo)
        .args(["--no-pager", "-c", "color.ui=false", "log", "-p", "--no-color", "--no-ext-diff", &range, "--"])
        .output().unwrap();
    assert!(plain.status.success());
    let text = String::from_utf8(plain.stdout).unwrap();
    assert!(text.contains("replacement message") && text.contains("+replacement text"));
    let listing = Listing::LogWithPatches { base, tip, paths: vec![] };
    assert_eq!(GitVcs::default().listing_size(&repo, listing), Ok(u64::try_from(text.chars().count()).unwrap()));
}

#[test]
fn listing_size_ignores_inherited_graft_child() {
    let Ok(repo) = std::env::var("CCVCSLIB_LISTING_GRAFT_REPO") else { return };
    let base = Revision(std::env::var("CCVCSLIB_LISTING_GRAFT_BASE").unwrap());
    let tip = Revision(std::env::var("CCVCSLIB_LISTING_GRAFT_TIP").unwrap());
    let expected = std::env::var("CCVCSLIB_LISTING_GRAFT_EXPECTED").unwrap().parse::<u64>().unwrap();
    let listing = Listing::LogWithPatches { base, tip, paths: vec![] };
    assert_eq!(GitVcs::default().listing_size(std::path::Path::new(&repo), listing), Ok(expected));
}

#[test]
fn listing_size_ignores_inherited_graft() {
    let tmp = TempDir::new("listing-inherited-graft");
    let repo = init_repo(&tmp.join("repo"));
    let base = git_out(&repo, &["rev-parse", "HEAD"]);
    fs::write(repo.join("README.md"), "first change\n").unwrap();
    commit_all(&repo, "first change");
    fs::write(repo.join("README.md"), "second change\n").unwrap();
    let tip = commit_all(&repo, "second change");
    let graft = tmp.join("grafts");
    fs::write(&graft, format!("{tip}\n")).unwrap();
    let range = format!("{base}..{tip}");
    let args = ["--no-pager", "-c", "color.ui=false", "log", "-p", "--no-color", "--no-ext-diff", &range, "--"];
    let plain = std::process::Command::new("git").current_dir(&repo).args(args)
        .env_remove("GIT_GRAFT_FILE").output().unwrap();
    assert!(plain.status.success());
    let text = String::from_utf8(plain.stdout).unwrap();
    let grafted = std::process::Command::new("git").current_dir(&repo).args(args)
        .env("GIT_GRAFT_FILE", &graft).output().unwrap();
    assert!(grafted.status.success());
    assert_ne!(text, String::from_utf8(grafted.stdout).unwrap());
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "git_vcs_stored_history::listing_size_ignores_inherited_graft_child", "--test-threads=1"])
        .env("CCVCSLIB_LISTING_GRAFT_REPO", &repo)
        .env("CCVCSLIB_LISTING_GRAFT_BASE", &base)
        .env("CCVCSLIB_LISTING_GRAFT_TIP", &tip)
        .env("CCVCSLIB_LISTING_GRAFT_EXPECTED", text.chars().count().to_string())
        .env("GIT_GRAFT_FILE", &graft)
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{stdout}");
}

#[cfg(unix)]
#[test]
fn commit_with_hooks_sees_replacement() {
    use std::os::unix::fs::PermissionsExt;
    let h = history("replace");
    let tree = Revision(git_out(&h.repo, &["rev-parse", &format!("{}^{{tree}}", h.parent.0)]));
    let hook = h.repo.join(".git/hooks/pre-commit");
    fs::write(&hook, format!("#!/bin/sh\ngit cat-file -p {} > hook-output\n", h.tip.0)).unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    GitVcs::default().commit_with_hooks(&h.repo, &tree, &[], "message", None, None).unwrap();
    let output = fs::read_to_string(h.repo.join("hook-output")).unwrap();
    assert!(output.ends_with("\n\ninit\n"), "{output}");
}

#[test]
fn working_tree_diff_reads_stored_tree() {
    let h = history("replace");
    assert_eq!(GitVcs::default().working_tree_diff(&h.repo, &h.tip), Ok(vec![]));
}
