// codechi:test zit
//! `GitVcs::own_store`, `checked_out`, `working_copy_changes`, `partial_paths` and the branch of
//! `sibling_working_copies` (questions 34-38) against real git: main and linked working copies, detached and unborn
//! HEADs, a HEAD naming a ref outside `refs/heads/`, a staged rename, a conflict, an untracked folder of files, ignored files, cone, non-cone and whole working
//! copies, a bare repository's siblings, and paths with spaces and non-ASCII letters.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::git_fixture::{assert_index_unchanged, commit_all, git_out, stale_file_and_index_snapshot};
use crate::test_repo::{add_worktree, git, init_repo, TempDir};
use ccvcslib::{CheckedOut, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyChanges};

/// One case of a question asked in a folder: its name, the folder, and the answer expected.
type Row<'a, T> = (&'a str, &'a Path, T);

fn paths(items: &[&str]) -> Vec<PathBuf> {
    items.iter().map(PathBuf::from).collect()
}

fn checked(branch: Option<&str>, revision: Option<&str>) -> CheckedOut {
    CheckedOut { branch: branch.map(String::from), revision: revision.map(|id| Revision(id.into())) }
}

#[test]
fn checked_out_index_unchanged() {
    let tmp = TempDir::new("checked-out-index");
    let repo = init_repo(&tmp.join("repo"));
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    let branch = git_out(&repo, &["symbolic-ref", "HEAD"]);
    let before = stale_file_and_index_snapshot(&repo);
    assert_eq!(GitVcs::default().checked_out(&repo), Ok(checked(Some(&branch), Some(&head))));
    assert_index_unchanged(&repo, before, "checked_out");
}

#[test]
fn working_copy_changes_index_unchanged() {
    let tmp = TempDir::new("working-copy-changes-index");
    let repo = init_repo(&tmp.join("repo"));
    let before = stale_file_and_index_snapshot(&repo);
    assert_eq!(GitVcs::default().working_copy_changes(&repo), Ok(WorkingCopyChanges::default()));
    assert_index_unchanged(&repo, before, "working_copy_changes");
}

#[test]
fn own_store_is_the_main_dot_git_or_the_linked_copys_own_folder() {
    let tmp = TempDir::new("vcs-own-store");
    let repo = init_repo(&tmp.join("rép o"));
    let wt = tmp.join("wt-é");
    add_worktree(&repo, &wt);
    let (repo_sub, wt_sub) = (repo.join("src/deep"), wt.join("src"));
    let rows: Vec<Row<PathBuf>> = vec![
        ("main", repo.as_path(), repo.join(".git")),
        ("main, from a subfolder", repo_sub.as_path(), repo.join(".git")),
        ("linked", wt.as_path(), repo.join(".git/worktrees/wt-é")),
        ("linked, from a subfolder", wt_sub.as_path(), repo.join(".git/worktrees/wt-é")),
    ];
    let vcs = GitVcs::default();
    for (case, dir, expected) in rows {
        assert_eq!(vcs.own_store(dir), Ok(expected), "{case}");
    }
    assert_eq!(vcs.own_store(&tmp.path), Err(VcsError::NotAWorkingCopy), "outside");
}

#[test]
fn checked_out_names_the_branch_and_commit_on_a_branch_detached_unborn_and_linked() {
    let tmp = TempDir::new("vcs-checked-out");
    let repo = init_repo(&tmp.join("repo"));
    let (head, main_branch) = (git_out(&repo, &["rev-parse", "HEAD"]), git_out(&repo, &["symbolic-ref", "HEAD"]));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    let detached = tmp.join("detached");
    git(&repo, &["worktree", "add", "-q", "--detach", detached.to_str().expect("utf-8 path")]);
    let unborn = tmp.join("unborn");
    std::fs::create_dir_all(&unborn).expect("mkdir");
    git(&unborn, &["init", "-q"]);
    crate::test_repo::own_config(&unborn);
    let unborn_branch = git_out(&unborn, &["symbolic-ref", "HEAD"]);
    let named = init_repo(&tmp.join("named"));
    git(&named, &["checkout", "-q", "-b", "féature/x"]);
    let named_head = git_out(&named, &["rev-parse", "HEAD"]);
    let sub = repo.join("src");
    let rows: Vec<Row<CheckedOut>> = vec![
        ("on a branch", repo.as_path(), checked(Some(main_branch.as_str()), Some(head.as_str()))),
        ("from a subfolder", sub.as_path(), checked(Some(main_branch.as_str()), Some(head.as_str()))),
        ("linked", wt.as_path(), checked(Some("refs/heads/wt"), Some(head.as_str()))),
        ("detached", detached.as_path(), checked(None, Some(head.as_str()))),
        ("unborn", unborn.as_path(), checked(Some(unborn_branch.as_str()), None)),
        ("a non-ASCII branch", named.as_path(), checked(Some("refs/heads/féature/x"), Some(named_head.as_str()))),
    ];
    let vcs = GitVcs::default();
    for (case, dir, expected) in rows {
        assert_eq!(vcs.checked_out(dir), Ok(expected), "{case}");
    }
    assert_eq!(vcs.checked_out(&tmp.path), Err(VcsError::NotAWorkingCopy), "outside");
}

#[test]
fn checked_out_fails_when_head_names_a_ref_outside_refs_heads() {
    let tmp = TempDir::new("vcs-checked-out-foreign");
    let unborn = tmp.join("unborn");
    std::fs::create_dir_all(&unborn).expect("mkdir");
    git(&unborn, &["init", "-q"]);
    crate::test_repo::own_config(&unborn);
    git(&unborn, &["symbolic-ref", "HEAD", "refs/foo/bar"]);
    let born = init_repo(&tmp.join("born"));
    git(&born, &["symbolic-ref", "HEAD", "refs/foo/bar"]);
    git(&born, &["commit", "-q", "--allow-empty", "-m", "on refs/foo/bar"]);
    let vcs = GitVcs::default();
    for (case, dir) in [("unborn", &unborn), ("with a commit", &born)] {
        assert_eq!(
            vcs.checked_out(dir),
            Err(VcsError::Failed("HEAD names no branch git status can show".into())),
            "{case}"
        );
    }
}

#[test]
fn working_copy_changes_lists_changed_and_untracked_files_and_leaves_ignored_ones_out() {
    let tmp = TempDir::new("vcs-wc-changes");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join(".gitignore"), "*.log\n").expect("write");
    commit_all(&repo, "ignore logs");
    let vcs = GitVcs::default();
    assert_eq!(vcs.working_copy_changes(&repo), Ok(WorkingCopyChanges::default()), "clean");
    std::fs::write(repo.join("README.md"), "# changed\n").expect("write");
    git(&repo, &["mv", "src/deep/sub/leaf.ts", "src/re named é.ts"]);
    std::fs::create_dir_all(repo.join("new dir/b")).expect("mkdir");
    for (file, text) in [("new dir/a.txt", "a\n"), ("new dir/b/c é.txt", "c\n"), ("debug.log", "i\n"), ("new dir/b/t.log", "i\n")] {
        std::fs::write(repo.join(file), text).expect("write");
    }
    let expected = WorkingCopyChanges {
        changed: paths(&["README.md", "src/deep/sub/leaf.ts", "src/re named é.ts"]),
        untracked: paths(&["new dir/a.txt", "new dir/b/c é.txt"]),
        conflicted: Vec::new(),
    };
    assert_eq!(vcs.working_copy_changes(&repo), Ok(expected.clone()), "from the top");
    assert_eq!(vcs.working_copy_changes(&repo.join("src")), Ok(expected), "from a subfolder");
    assert_eq!(vcs.working_copy_changes(&tmp.path), Err(VcsError::NotAWorkingCopy), "outside");
}

#[test]
fn working_copy_changes_lists_a_conflict_apart_from_the_merged_changes() {
    let tmp = TempDir::new("vcs-wc-conflict");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["checkout", "-q", "-b", "side"]);
    std::fs::write(repo.join("README.md"), "# side\n").expect("write");
    std::fs::write(repo.join("side.txt"), "s\n").expect("write");
    commit_all(&repo, "side");
    git(&repo, &["checkout", "-q", "-"]);
    std::fs::write(repo.join("README.md"), "# main\n").expect("write");
    commit_all(&repo, "main");
    let merge = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "merge", "-q", "--no-edit", "side"])
        .current_dir(&repo)
        .stdin(Stdio::null())
        .output()
        .expect("git runs");
    assert!(!merge.status.success(), "the merge stops on the conflict");
    let expected = WorkingCopyChanges {
        changed: paths(&["side.txt"]),
        untracked: Vec::new(),
        conflicted: paths(&["README.md"]),
    };
    assert_eq!(GitVcs::default().working_copy_changes(&repo), Ok(expected));
}

#[test]
fn partial_paths_lists_the_cone_and_refuses_non_cone_and_whole_copies() {
    let tmp = TempDir::new("vcs-partial");
    let repo = init_repo(&tmp.join("repo"));
    for file in ["d1/x/f.txt", "d 2/g.txt", "dé/h.txt"] {
        let path = repo.join(file);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("mkdir");
        std::fs::write(path, "x\n").expect("write");
    }
    commit_all(&repo, "folders");
    let vcs = GitVcs::default();
    let whole = vcs.partial_paths(&repo);
    assert!(matches!(&whole, Err(VcsError::Failed(failure)) if failure.exit_status == Some(128)), "{whole:?}");
    git(&repo, &["sparse-checkout", "set", "--cone"]);
    assert_eq!(vcs.partial_paths(&repo), Ok(Vec::new()), "an empty cone");
    git(&repo, &["sparse-checkout", "set", "--cone", "d1/x", "d 2", "dé"]);
    let cone = paths(&["d 2", "d1/x", "dé"]);
    assert_eq!(vcs.partial_paths(&repo), Ok(cone.clone()), "a cone");
    assert_eq!(vcs.partial_paths(&repo.join("d1")), Ok(cone), "a cone, from a subfolder");
    git(&repo, &["sparse-checkout", "set", "--no-cone", "/d1/", "!/d1/x"]);
    assert_eq!(vcs.partial_paths(&repo), Err(VcsError::Failed("not cone mode".into())), "non-cone patterns");
}

#[test]
fn sibling_working_copies_give_no_branch_for_a_bare_or_detached_copy() {
    let tmp = TempDir::new("vcs-siblings-bare");
    let repo = init_repo(&tmp.join("repo"));
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    let bare = tmp.join("bare.git");
    git(&tmp.path, &["clone", "-q", "--bare", repo.to_str().expect("utf-8 path"), bare.to_str().expect("utf-8 path")]);
    crate::test_repo::own_config(&bare);
    let (detached, topic) = (tmp.join("detached"), tmp.join("topic"));
    git(&bare, &["worktree", "add", "-q", "--detach", detached.to_str().expect("utf-8 path")]);
    git(&bare, &["worktree", "add", "-q", "-b", "topic", topic.to_str().expect("utf-8 path")]);
    let mut expected = vec![
        SiblingWorkingCopy { root: bare, revision: None, branch: None },
        SiblingWorkingCopy { root: detached.clone(), revision: Some(Revision(head.clone())), branch: None },
        SiblingWorkingCopy { root: topic, revision: Some(Revision(head)), branch: Some("refs/heads/topic".into()) },
    ];
    // The order of linked copies is git's; this test does not depend on it, and sorts both sides.
    let mut answer = GitVcs::default().sibling_working_copies(&detached).expect("an answer");
    answer.sort_by(|a, b| a.root.cmp(&b.root));
    expected.sort_by(|a, b| a.root.cmp(&b.root));
    assert_eq!(answer, expected);
}

#[cfg(unix)]
#[test]
fn symlink_to_neither_file_nor_folder_is_none() {
    let dir = TempDir::new("own-repository-device");
    std::os::unix::fs::symlink("/dev/null", dir.join(".git")).unwrap();
    assert_eq!(GitVcs::default().own_repository(&dir.path), Ok(ccvcslib::OwnRepository::None));
}
