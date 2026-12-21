// codechi:test zit

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{ChangeKind, ChangedPath, Changes, ChangesSince, GitVcs, Revision, Vcs, VcsError};

use crate::git_fixture::{assert_index_unchanged, commit_all, git_out, stale_file_and_index_snapshot};

fn changed(path: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: path.into(), kind }
}

fn head(repo: &Path) -> Revision {
    Revision(git_out(repo, &["rev-parse", "HEAD"]))
}

fn since(revision: &Revision) -> ChangesSince {
    ChangesSince::Revision(revision.clone())
}

fn plain_patch(repo: &Path, base: &Revision) -> String {
    let output = Command::new("git").current_dir(repo).args([
        "--no-optional-locks", "-c", "core.quotePath=false", "diff", "--unified=0", "--inter-hunk-context=0",
        "--no-color", "--no-ext-diff", "--no-textconv", "--find-renames", "--relative", "--src-prefix=a/",
        "--dst-prefix=b/", &base.0, "--",
    ]).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn resolve_revision_names_the_commit_of_a_branch_tag_head_or_id() {
    let tmp = TempDir::new("vcs-resolve");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["branch", "feature"]);
    git(&repo, &["tag", "-a", "v1", "-m", "v1"]);
    let id = git_out(&repo, &["rev-parse", "HEAD"]);
    for name in ["feature", "v1", "HEAD", id.as_str()] {
        let expected = git_out(&repo, &["rev-parse", &format!("{name}^{{commit}}")]);
        assert_eq!(GitVcs::default().resolve_revision(&repo, name), Ok(Some(Revision(expected))), "{name}");
    }
}

#[test]
fn common_ancestor_is_where_a_branch_was_cut() {
    let tmp = TempDir::new("vcs-ancestor");
    let repo = init_repo(&tmp.join("repo"));
    let cut = head(&repo);
    git(&repo, &["checkout", "-q", "-b", "side"]);
    fs::write(repo.join("side.ts"), "s\n").unwrap();
    commit_all(&repo, "side");
    git(&repo, &["checkout", "-q", "-"]);
    fs::write(repo.join("main.ts"), "m\n").unwrap();
    commit_all(&repo, "main");
    assert_eq!(GitVcs::default().common_ancestor(&repo, "side"), Ok(Some(cut)));
    for name in ["--all", "-h"] {
        assert_eq!(GitVcs::default().common_ancestor(&repo, name), Ok(None), "{name}");
    }
    assert!(matches!(GitVcs::default().common_ancestor(&repo, "no-such-branch"), Err(VcsError::Failed(_))));
}

#[test]
fn changes_since_a_revision_reach_the_working_tree_but_not_untracked_files() {
    let tmp = TempDir::new("vcs-changes-tree");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    fs::write(repo.join("committed.ts"), "c\n").unwrap();
    commit_all(&repo, "committed");
    fs::write(repo.join("staged.ts"), "s\n").unwrap();
    git(&repo, &["add", "staged.ts"]);
    fs::write(repo.join("README.md"), "# unstaged\n").unwrap();
    fs::write(repo.join("untracked.ts"), "u\n").unwrap();
    let found = GitVcs::default().changes(&repo, &since(&base)).unwrap().unwrap();
    assert_eq!(
        found.paths,
        [
            changed("README.md", ChangeKind::Changed),
            changed("committed.ts", ChangeKind::Added),
            changed("staged.ts", ChangeKind::Added),
        ]
    );
}

#[test]
fn no_refresh_changes_touched_clean_index() {
    let tmp = TempDir::new("changes-touched-clean");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    let before = stale_file_and_index_snapshot(&repo);
    assert_eq!(GitVcs::default().changes(&repo, &since(&base)),
        Ok(Some(Changes { paths: vec![], patch: Some(String::new()) })));
    assert_index_unchanged(&repo, before, "changes on a touched clean copy");
}

#[test]
fn no_refresh_changes_split_index_new_base_writes_no_shared_base() {
    let max_change = "0";
    let tmp = TempDir::new("changes-split");
    let repo = init_repo(&tmp.join("repo"));
    let base = head(&repo);
    git(&repo, &["config", "core.splitIndex", "true"]);
    git(&repo, &["config", "splitIndex.maxPercentChange", max_change]);
    git(&repo, &["update-index", "--split-index"]);
    fs::write(repo.join("src/deep/sub/leaf.ts"), "changed split index\n").unwrap();
    let expected_patch = plain_patch(&repo, &base);
    stale_file_and_index_snapshot(&repo);
    let shared = || {
        let mut names: Vec<_> = fs::read_dir(repo.join(".git")).unwrap()
            .map(|entry| entry.unwrap().file_name())
            .filter(|name| name.to_string_lossy().starts_with("sharedindex."))
            .collect();
        names.sort();
        names
    };
    let before_shared = shared();
    let shared_contents: Vec<_> = before_shared.iter()
        .map(|name| fs::read(repo.join(".git").join(name)).unwrap()).collect();
    let before_index = fs::read(repo.join(".git/index")).unwrap();
    let found = GitVcs::default().changes(&repo, &since(&base)).unwrap().unwrap();
    let after_shared = shared();
    assert_eq!(found.paths, [changed("src/deep/sub/leaf.ts", ChangeKind::Changed)], "max={max_change}");
    assert_eq!(found.patch, Some(expected_patch), "max={max_change}");
    assert_eq!(after_shared, before_shared);
    for (name, contents) in before_shared.iter().zip(&shared_contents) {
        assert_eq!(&fs::read(repo.join(".git").join(name)).unwrap(), contents);
    }
    assert!(fs::read(repo.join(".git/index")).unwrap() == before_index, "index bytes changed, max={max_change}");
}

#[test]
fn no_refresh_changes_sparse_index() {
    let tmp = TempDir::new("changes-sparse-index");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir_all(repo.join("outside/deep")).unwrap();
    fs::write(repo.join("outside/deep/file"), "outside\n").unwrap();
    let base = Revision(commit_all(&repo, "outside"));
    git(&repo, &["sparse-checkout", "init", "--cone", "--sparse-index"]);
    git(&repo, &["sparse-checkout", "set", "src"]);
    assert!(git_out(&repo, &["ls-files", "--sparse"]).lines().any(|path| path == "outside/"));
    fs::write(repo.join("src/deep/sub/leaf.ts"), "inside changed\n").unwrap();
    let expected_patch = plain_patch(&repo, &base);
    let before = stale_file_and_index_snapshot(&repo);
    let found = GitVcs::default().changes(&repo, &since(&base)).unwrap().unwrap();
    assert_eq!(found.paths, [changed("src/deep/sub/leaf.ts", ChangeKind::Changed)]);
    assert_eq!(found.patch, Some(expected_patch));
    assert_index_unchanged(&repo, before, "changes in a sparse index");
    assert_eq!(git_out(&repo, &["diff", "--name-status", "--find-renames", "--relative", &base.0, "--"]),
        "M\tsrc/deep/sub/leaf.ts");
}

#[test]
fn tracked_changes_see_staged_and_unstaged_edits_below_the_folder_only() {
    let tmp = TempDir::new("vcs-tracked");
    let repo = init_repo(&tmp.join("repo"));
    let tracked = |dir: &Path| GitVcs::default().tracked_changes(dir);
    assert_eq!(tracked(&repo), Ok(false), "clean");
    fs::write(repo.join("untracked.ts"), "u\n").unwrap();
    assert_eq!(tracked(&repo), Ok(false), "only an untracked file");
    fs::write(repo.join("README.md"), "# edited\n").unwrap();
    assert_eq!(tracked(&repo), Ok(true), "unstaged edit");
    assert_eq!(tracked(&repo.join("src")), Ok(false), "the edit is outside src/");
    git(&repo, &["add", "README.md"]);
    assert_eq!(tracked(&repo), Ok(true), "staged edit only");
    commit_all(&repo, "edit");
    assert_eq!(tracked(&repo), Ok(false), "committed");
}
