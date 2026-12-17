// codechi:test zit
//! Working-copy writes through `Vcs` against real git.

use std::fs;
use std::path::{Path, PathBuf};

use ccvcslib::{GitVcs, MoveOutcome, Revision, Vcs, VcsError, VcsFailure};
use crate::git_fixture::{commit_all, git_out, object_present, partial_clone};
use crate::test_repo::{add_worktree, git, init_repo, TempDir};

fn tree(repo: &Path, revision: &str) -> Revision {
    Revision(git_out(repo, &["rev-parse", &format!("{revision}^{{tree}}")]))
}

fn assert_message(result: Result<(), VcsError>, expected: &str) {
    assert!(matches!(
        result,
        Err(VcsError::Failed(VcsFailure { message, exit_status: None, .. })) if message == expected
    ));
}

fn assert_exit(result: Result<(), VcsError>, expected: i32) {
    assert!(matches!(result, Err(VcsError::Failed(VcsFailure { exit_status: Some(code), .. })) if code == expected));
}

fn add_cone_files(repo: &Path) -> Revision {
    for (path, contents) in [("d/file", "d contents\n"), ("e/file", "e contents\n")] {
        fs::create_dir_all(repo.join(path).parent().unwrap()).unwrap();
        fs::write(repo.join(path), contents).unwrap();
    }
    Revision(commit_all(repo, "cone files"))
}

#[test]
fn set_index_replaces_index_preserves_files_and_sparse_state() {
    let tmp = TempDir::new("set-index");
    let repo = init_repo(&tmp.join("repo"));
    let old = tree(&repo, "HEAD");
    fs::write(repo.join("README.md"), "new contents\n").unwrap();
    fs::write(repo.join("added"), "added\n").unwrap();
    let head = commit_all(&repo, "new tree");
    let vcs = GitVcs::default();
    for _ in 0..2 {
        vcs.set_index(&repo, &old).unwrap();
        assert_eq!(git_out(&repo, &["write-tree"]), old.0);
        assert_eq!(fs::read_to_string(repo.join("README.md")).unwrap(), "new contents\n");
        assert_eq!(fs::read_to_string(repo.join("added")).unwrap(), "added\n");
        assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
    }
    for (value, message) in [(Revision(head.clone()), "not a tree id"), (Revision("abcd".into()), "not a revision id")] {
        assert_message(vcs.set_index(&repo, &value), message);
    }

    let sparse = init_repo(&tmp.join("sparse"));
    add_cone_files(&sparse);
    git(&sparse, &["sparse-checkout", "set", "--cone", "d"]);
    fs::write(sparse.join("d/file"), "staged edit\n").unwrap();
    git(&sparse, &["add", "d/file"]);
    vcs.set_index(&sparse, &tree(&sparse, "HEAD")).unwrap();
    assert_eq!(git_out(&sparse, &["ls-files", "-t", "e/file"]), "S e/file");
    assert_eq!(git_out(&sparse, &["ls-files", "-t", "src/deep/sub/leaf.ts"]), "S src/deep/sub/leaf.ts");
    assert_eq!(fs::read_to_string(sparse.join("d/file")).unwrap(), "staged edit\n");
    assert_eq!(git_out(&sparse, &["diff", "--cached", "--name-only"]), "");
    fs::write(sparse.join("d/file"), "d contents\n").unwrap();
    assert_eq!(git_out(&sparse, &["status", "--porcelain"]), "");
}

#[test]
fn set_index_reset_preserves_unstaged_edit_in_full_copy() {
    let tmp = TempDir::new("set-index-edit");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("README.md"), "version one\n").unwrap();
    let target = tree(&repo, &commit_all(&repo, "version one"));
    fs::write(repo.join("README.md"), "version two\n").unwrap();
    commit_all(&repo, "version two");
    fs::write(repo.join("README.md"), "local edit\n").unwrap();

    assert_eq!(GitVcs::default().set_index(&repo, &target), Ok(()));
    assert_eq!(git_out(&repo, &["write-tree"]), target.0);
    assert_eq!(fs::read(repo.join("README.md")).unwrap(), b"local edit\n");
}

#[test]
fn set_index_reset_preserves_unstaged_edit_and_cone() {
    let tmp = TempDir::new("set-index-sparse-edit");
    let repo = init_repo(&tmp.join("repo"));
    let target = tree(&repo, &add_cone_files(&repo).0);
    fs::write(repo.join("d/file"), "new d contents\n").unwrap();
    fs::write(repo.join("e/file"), "new e contents\n").unwrap();
    commit_all(&repo, "new cone files");
    git(&repo, &["sparse-checkout", "set", "--cone", "d"]);
    fs::write(repo.join("d/file"), "local edit\n").unwrap();

    assert_eq!(GitVcs::default().set_index(&repo, &target), Ok(()));
    assert_eq!(git_out(&repo, &["write-tree"]), target.0);
    assert_eq!(git_out(&repo, &["ls-files", "-t", "d/file"]), "H d/file");
    assert_eq!(git_out(&repo, &["ls-files", "-t", "e/file"]), "S e/file");
    assert!(!repo.join("e/file").exists());
    assert_eq!(fs::read(repo.join("d/file")).unwrap(), b"local edit\n");
}

#[test]
fn set_index_marks_only_absent_entries_outside_the_cone() {
    for (row, folder, sparse_index) in
        [("top", "", false), ("sub-folder in the cone", "a", false), ("top, sparse index", "", true)]
    {
        let tmp = TempDir::new("set-index-sparse-added");
        let repo = init_repo(&tmp.join("repo"));
        fs::create_dir(repo.join("a")).unwrap();
        fs::write(repo.join("a/file"), "a contents\n").unwrap();
        commit_all(&repo, "cone a");
        git(&repo, if sparse_index {
            &["sparse-checkout", "set", "--cone", "--sparse-index", "a"]
        } else {
            &["sparse-checkout", "set", "--cone", "a"]
        });
        for path in ["b/new", "c/gone"] {
            fs::create_dir_all(repo.join(path).parent().unwrap()).unwrap();
            fs::write(repo.join(path), format!("{path} bytes\n")).unwrap();
            git(&repo, &["add", "--sparse", path]);
        }
        git(&repo, &["commit", "-q", "-m", "outside the cone"]);
        let target = tree(&repo, "HEAD");
        git(&repo, &["rm", "-q", "--sparse", "c/gone"]);
        git(&repo, &["commit", "-q", "-m", "c/gone removed"]);
        assert!(!repo.join("c/gone").exists(), "{row}");

        assert_eq!(GitVcs::default().set_index(&repo.join(folder), &target), Ok(()), "{row}");
        assert_eq!(git_out(&repo, &["write-tree"]), target.0, "{row}");
        assert_eq!(fs::read(repo.join("b/new")).unwrap(), b"b/new bytes\n", "{row}");
        assert_eq!(git_out(&repo, &["ls-files", "-t", "b/new"]), "H b/new", "{row}");
        assert_eq!(git_out(&repo, &["ls-files", "-t", "c/gone"]), "S c/gone", "{row}");
        assert!(!repo.join("c/gone").exists(), "{row}");
        let status = git_out(&repo, &["status", "--porcelain"]);
        assert!(!status.lines().any(|line| line[..2].contains('D')), "{row}: {status}");
    }
}

#[test]
fn set_index_marks_an_entry_under_a_file_outside_the_cone() {
    let tmp = TempDir::new("set-index-under-file");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir(repo.join("a")).unwrap();
    fs::write(repo.join("a/file"), "a contents\n").unwrap();
    commit_all(&repo, "cone a");
    git(&repo, &["sparse-checkout", "set", "--cone", "a"]);
    fs::create_dir(repo.join("x")).unwrap();
    fs::write(repo.join("x/y"), "x/y bytes\n").unwrap();
    git(&repo, &["add", "--sparse", "x/y"]);
    git(&repo, &["commit", "-q", "-m", "x/y outside the cone"]);
    let target = tree(&repo, "HEAD");
    git(&repo, &["rm", "-q", "--sparse", "x/y"]);
    git(&repo, &["commit", "-q", "-m", "x/y removed"]);
    let _ = fs::remove_dir(repo.join("x"));
    fs::write(repo.join("x"), "a file named x\n").unwrap();

    assert_eq!(GitVcs::default().set_index(&repo, &target), Ok(()));
    assert_eq!(git_out(&repo, &["ls-files", "-t", "x/y"]), "S x/y");
    assert_eq!(fs::read(repo.join("x")).unwrap(), b"a file named x\n");
}

#[test]
fn set_index_reset_resolves_unmerged_index_without_touching_file() {
    let tmp = TempDir::new("set-index-unmerged");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("README.md"), "base\n").unwrap();
    let base = commit_all(&repo, "base");
    git(&repo, &["checkout", "-b", "other"]);
    fs::write(repo.join("README.md"), "theirs\n").unwrap();
    commit_all(&repo, "theirs");
    git(&repo, &["checkout", "--detach", &base]);
    fs::write(repo.join("README.md"), "ours\n").unwrap();
    let target = tree(&repo, &commit_all(&repo, "ours"));
    let merge = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t", "merge", "--no-edit", "other"])
        .current_dir(&repo)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .output().unwrap();
    assert_eq!(merge.status.code(), Some(1));
    assert_eq!(git_out(&repo, &["ls-files", "-u"]).lines().count(), 3);
    let markers = fs::read(repo.join("README.md")).unwrap();
    assert!(markers.windows(7).any(|part| part == b"<<<<<<<"));

    assert_eq!(GitVcs::default().set_index(&repo, &target), Ok(()));
    assert_eq!(git_out(&repo, &["ls-files", "-u"]), "");
    assert_eq!(git_out(&repo, &["write-tree"]), target.0);
    assert_eq!(fs::read(repo.join("README.md")).unwrap(), markers);
}

#[test]
fn move_working_copy_moves_or_reports_every_blocker() {
    for case in ["moved", "two blockers", "staged change to a path the move deletes", "subfolder", "unstaged and staged blockers", "deleted and untracked", "untracked removed"] {
        let tmp = TempDir::new("move-working-copy");
        let repo = init_repo(&tmp.join("repo"));
        fs::create_dir_all(repo.join("d")).unwrap();
        fs::write(repo.join("d/changed"), "before\n").unwrap();
        fs::write(repo.join("d/deleted"), "delete me\n").unwrap();
        fs::write(repo.join("keep"), "before keep\n").unwrap();
        let from_commit = commit_all(&repo, "from");
        let from = tree(&repo, &from_commit);
        fs::write(repo.join("d/changed"), "after\n").unwrap();
        fs::remove_file(repo.join("d/deleted")).unwrap();
        fs::write(repo.join("d/added"), "added\n").unwrap();
        let to = tree(&repo, &commit_all(&repo, "to"));
        git(&repo, &["reset", "--hard", &from_commit]);
        fs::write(repo.join("keep"), "local keep\n").unwrap();
        match case {
            "moved" => {}
            "two blockers" | "subfolder" => {
                fs::write(repo.join("d/changed"), "local change\n").unwrap();
                fs::write(repo.join("d/added"), "untracked\n").unwrap();
            }
            "staged change to a path the move deletes" | "unstaged and staged blockers" => {
                if case == "unstaged and staged blockers" {
                    fs::write(repo.join("d/changed"), "local change\n").unwrap();
                }
                fs::write(repo.join("d/deleted"), "staged\n").unwrap();
                git(&repo, &["add", "d/deleted"]);
            }
            "deleted and untracked" => {
                fs::remove_file(repo.join("d/changed")).unwrap();
                fs::write(repo.join("d/added"), "untracked\n").unwrap();
            }
            "untracked removed" => git(&repo, &["rm", "--cached", "d/deleted"]),
            _ => unreachable!(),
        }
        let index_before = git_out(&repo, &["ls-files", "-s"]);
        let changed_before = fs::read(repo.join("d/changed")).ok();
        let deleted_before = fs::read(repo.join("d/deleted")).unwrap();
        let added_before = fs::read(repo.join("d/added")).ok();
        let dir = if case == "subfolder" { repo.join("d") } else { repo.clone() };
        let outcome = GitVcs::default().move_working_copy(&dir, &from, &to).unwrap();
        if case == "moved" {
            assert_eq!(outcome, MoveOutcome::Moved);
            assert_eq!(git_out(&repo, &["write-tree"]), to.0);
            assert_eq!(fs::read_to_string(repo.join("d/changed")).unwrap(), "after\n");
            assert_eq!(fs::read_to_string(repo.join("d/added")).unwrap(), "added\n");
            assert!(!repo.join("d/deleted").exists());
            assert_eq!(fs::read_to_string(repo.join("keep")).unwrap(), "local keep\n");
        } else {
            let paths = match case {
                "staged change to a path the move deletes" | "untracked removed" => vec!["d/deleted"],
                "unstaged and staged blockers" => vec!["d/changed", "d/deleted"],
                "deleted and untracked" => vec!["d/added"],
                _ => vec!["d/added", "d/changed"],
            };
            assert_eq!(outcome, MoveOutcome::Refused { paths: paths.into_iter().map(String::from).collect() }, "{case}");
            assert_eq!(git_out(&repo, &["ls-files", "-s"]), index_before, "{case}");
            assert_eq!(fs::read(repo.join("d/changed")).ok(), changed_before);
            assert_eq!(fs::read(repo.join("d/deleted")).unwrap(), deleted_before);
            assert_eq!(fs::read(repo.join("d/added")).ok(), added_before);
            assert_eq!(fs::read_to_string(repo.join("keep")).unwrap(), "local keep\n", "{case}");
        }
        assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), from_commit, "{case}");
    }
}

#[test]
fn move_working_copy_refuses_untracked_in_and_outside_cone() {
    for path in ["a/new.txt", "b/new.txt"] {
        let tmp = TempDir::new("move-sparse-untracked");
        let repo = init_repo(&tmp.join("repo"));
        fs::create_dir_all(repo.join("a")).unwrap();
        fs::write(repo.join("a/keep"), "keep\n").unwrap();
        let head = commit_all(&repo, "from");
        let from = tree(&repo, &head);
        fs::create_dir_all(repo.join(path).parent().unwrap()).unwrap();
        fs::write(repo.join(path), "tree value\n").unwrap();
        let to = tree(&repo, &commit_all(&repo, "to"));
        git(&repo, &["reset", "--hard", &head]);
        git(&repo, &["sparse-checkout", "set", "--cone", "a"]);
        fs::create_dir_all(repo.join(path).parent().unwrap()).unwrap();
        fs::write(repo.join(path), "untracked value\n").unwrap();
        let index = git_out(&repo, &["ls-files", "-s"]);
        let outcome = GitVcs::default().move_working_copy(&repo, &from, &to);
        assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head, "{path}: HEAD");
        assert_eq!(outcome, Ok(MoveOutcome::Refused { paths: vec![path.into()] }), "{path}: outcome");
        let kept = fs::read(repo.join(path)).unwrap_or_else(|e| panic!("{path}: {e:?}"));
        assert_eq!(kept, b"untracked value\n", "{path}: untracked file");
        assert_eq!(git_out(&repo, &["ls-files", "-s"]), index, "{path}: index");
    }
}

#[test]
fn move_working_copy_refreshes_a_touched_tracked_file() {
    let tmp = TempDir::new("move-touched");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir_all(repo.join("a")).unwrap();
    fs::write(repo.join("a/x"), "before\n").unwrap();
    let head = commit_all(&repo, "from");
    let from = tree(&repo, &head);
    fs::write(repo.join("a/x"), "after\n").unwrap();
    let to = tree(&repo, &commit_all(&repo, "to"));
    git(&repo, &["reset", "--hard", &head]);
    // Opened for writing: Windows sets a file's times only through a handle with write access.
    fs::OpenOptions::new().write(true).open(repo.join("a/x")).unwrap().set_times(
        fs::FileTimes::new().set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(4_070_908_800)),
    ).unwrap();
    let outcome = GitVcs::default().move_working_copy(&repo, &from, &to);
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
    assert_eq!(outcome, Ok(MoveOutcome::Moved));
    assert_eq!(git_out(&repo, &["write-tree"]), to.0);
}

#[test]
fn move_working_copy_overwrites_an_ignored_file() {
    let tmp = TempDir::new("move-ignored");
    let repo = init_repo(&tmp.join("repo"));
    let head = git_out(&repo, &["rev-parse", "HEAD"]);
    let from = tree(&repo, &head);
    fs::write(repo.join("new.txt"), "tree value\n").unwrap();
    let to = tree(&repo, &commit_all(&repo, "to"));
    git(&repo, &["reset", "--hard", &head]);
    fs::write(repo.join(".git/info/exclude"), "new.txt\n").unwrap();
    fs::write(repo.join("new.txt"), "ignored value\n").unwrap();
    let outcome = GitVcs::default().move_working_copy(&repo, &from, &to);
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
    assert_eq!(outcome, Ok(MoveOutcome::Moved));
    assert_eq!(fs::read(repo.join("new.txt")).unwrap(), b"tree value\n");
    assert_eq!(git_out(&repo, &["write-tree"]), to.0);
}

/// Every ref in `repo` with the object it points at, remote-tracking refs included.
fn refs(repo: &Path) -> String {
    git_out(repo, &["for-each-ref"])
}

#[test]
fn write_paths_from_fetches_missing_blob() {
    let tmp = TempDir::new("write-paths-lazy-fetch");
    let (repo, commit, blob) = partial_clone(&tmp.path);
    // Origin's branch moves ahead of the clone's `refs/remotes/origin/*`, so a fetch that updated a ref would change
    // `refs` below: with origin unchanged, even a ref-moving fetch would leave every ref where it was.
    let source = tmp.join("source");
    fs::write(source.join("ahead.txt"), "ahead\n").unwrap();
    commit_all(&source, "ahead of the clone");
    let refs_before = refs(&repo);
    assert!(refs_before.contains("refs/remotes/origin/"), "{refs_before}");
    assert!(!repo.join(".git/FETCH_HEAD").exists());
    let result = GitVcs::default().write_paths_from(&repo, &tree(&repo, &commit), &["README.md".into()]);
    assert_eq!(result, Ok(()));
    assert_eq!(fs::read(repo.join("README.md")).unwrap(), b"# fixture\n");
    assert!(object_present(&repo, &blob));
    assert_eq!(refs(&repo), refs_before);
    assert!(!repo.join(".git/FETCH_HEAD").exists());
}

#[test]
fn write_paths_from_fails_and_writes_nothing_when_the_fetch_fails() {
    let tmp = TempDir::new("write-paths-fetch-fails");
    let (repo, commit, blob) = partial_clone(&tmp.path);
    // The promisor remote's URL names the source folder; moved away, it can no longer be reached.
    fs::rename(tmp.join("source"), tmp.join("moved")).unwrap();
    let files = git_out(&repo, &["ls-tree", "-r", "--name-only", &commit]);
    let present = |repo: &Path| files.lines().filter(|path| repo.join(path).exists()).collect::<Vec<_>>();
    let present_before = present(&repo);
    let index_before = fs::read(repo.join(".git/index")).ok();
    let refs_before = refs(&repo);
    let result = GitVcs::default().write_paths_from(&repo, &tree(&repo, &commit), &["README.md".into()]);
    match result {
        Err(VcsError::Failed(f)) => {
            // The prefetch's own fetch fails on the unreachable remote; the restore's lazy fetch would fail too, with
            // "unable to read sha1 file", so its absence shows the prefetch answered and the restore never ran.
            assert!(f.message.contains("does not appear to be a git repository"), "{f:?}");
            assert!(!f.message.contains("unable to read sha1 file"), "{f:?}");
            assert!(f.exit_status.is_some(), "{f:?}");
        }
        other => panic!("expected Failed, got {other:?}"),
    }
    assert_eq!(fs::read(repo.join(".git/index")).ok(), index_before);
    assert!(!repo.join("README.md").exists());
    assert_eq!(present(&repo), present_before);
    assert!(!object_present(&repo, &blob));
    assert_eq!(refs(&repo), refs_before);
}

#[test]
fn write_paths_from_writes_leading_dash_paths() {
    let tmp = TempDir::new("write-dash-paths");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir_all(repo.join("a")).unwrap();
    for (path, contents) in [("-x", "root tree\n"), ("a/-y", "nested tree\n")] {
        fs::write(repo.join(path), contents).unwrap();
    }
    let source = tree(&repo, &commit_all(&repo, "source"));
    for path in ["-x", "a/-y"] { fs::write(repo.join(path), "later\n").unwrap(); }
    let head = commit_all(&repo, "later");
    let result = GitVcs::default().write_paths_from(&repo, &source, &["-x".into(), "a/-y".into()]);
    assert_eq!(result, Ok(()));
    for (path, contents) in [("-x", "root tree\n"), ("a/-y", "nested tree\n")] {
        assert_eq!(fs::read_to_string(repo.join(path)).unwrap(), contents, "{path}");
        assert_eq!(git_out(&repo, &["show", &format!(":{path}")]), contents.trim_end(), "{path}");
    }
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
}

// Windows cannot hold a file name with `*`, and every row here turns on `a*` (spec section 13).
#[cfg(not(windows))]
#[test]
fn write_paths_from_writes_literal_paths_and_refuses_missing_paths() {
    let tmp = TempDir::new("write-paths-from");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("a*"), "tree value\n").unwrap();
    fs::write(repo.join("ab"), "untouched\n").unwrap();
    let source = tree(&repo, &commit_all(&repo, "source"));
    fs::write(repo.join("a*"), "committed later\n").unwrap();
    fs::write(repo.join("removed"), "added later\n").unwrap();
    let head = commit_all(&repo, "later");
    fs::write(repo.join("a*"), "local edit\n").unwrap();
    fs::write(repo.join("ab"), "local untouched\n").unwrap();
    let vcs = GitVcs::default();
    for _ in 0..2 {
        vcs.write_paths_from(&repo, &source, &["a*".into()]).unwrap();
        assert_eq!(fs::read_to_string(repo.join("a*")).unwrap(), "tree value\n");
        assert_eq!(git_out(&repo, &["show", ":a*"]), "tree value");
        assert_eq!(fs::read_to_string(repo.join("ab")).unwrap(), "local untouched\n");
        assert_eq!(git_out(&repo, &["show", ":ab"]), "untouched");
        assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
    }
    fs::write(repo.join("a*"), "local edit\n").unwrap();
    fs::write(repo.join("removed"), "local removed edit\n").unwrap();
    let index = git_out(&repo, &["ls-files", "-s"]);
    assert_message(vcs.write_paths_from(&repo, &source, &["a*".into(), "removed".into()]), "not in tree: removed");
    assert_eq!(fs::read_to_string(repo.join("a*")).unwrap(), "local edit\n");
    assert_eq!(fs::read_to_string(repo.join("removed")).unwrap(), "local removed edit\n");
    assert_eq!(git_out(&repo, &["ls-files", "-s"]), index);
    assert_eq!(git_out(&repo, &["rev-parse", "HEAD"]), head);
}

#[test]
fn write_paths_from_failed_reads_report_read_config() {
    let tmp = TempDir::new("write-paths-read-config");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(tmp.join("bad-tree"), b"garbage\n").unwrap();
    let bad = git_out(
        &repo,
        &["hash-object", "-t", "tree", "--literally", "-w", tmp.join("bad-tree").to_str().unwrap()],
    );
    fs::write(tmp.join("listing"), format!("040000 tree {bad}\td\n")).unwrap();
    let root = std::process::Command::new("git")
        .args(["mktree", "--missing"])
        .current_dir(&repo)
        .stdin(fs::File::open(tmp.join("listing")).unwrap())
        .output().unwrap();
    assert!(root.status.success(), "mktree: {root:?}");
    let root = String::from_utf8(root.stdout).unwrap().trim().to_owned();
    let rows = [
        ("refuse_missing ls-tree", &bad, vec!["-c", "diff.autoRefreshIndex=false", "ls-tree", "-z", &bad, "--", "d"]),
        (
            "prefetch ls-tree -r",
            &root,
            vec!["-c", "diff.autoRefreshIndex=false", "ls-tree", "-r", "-z", &root, "--", "d"],
        ),
    ];
    let mut failures = Vec::new();
    for (name, tree, expected) in rows {
        let result = GitVcs::default().write_paths_from(&repo, &Revision(tree.clone()), &["d".into()]);
        let Err(VcsError::Failed(failure)) = result else { panic!("{name}: expected Failed: {result:?}") };
        assert_eq!(failure.exit_status, Some(128), "{name}");
        if failure.args != expected {
            failures.push((name, failure.args, expected));
        }
    }
    assert!(failures.is_empty(), "read args (name, actual, expected): {failures:#?}");
}

#[test]
fn write_paths_from_folder_preserves_files_the_tree_lacks() {
    let tmp = TempDir::new("write-paths-folder");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir(repo.join("d")).unwrap();
    fs::write(repo.join("d/x"), "tree x\n").unwrap();
    let source = tree(&repo, &commit_all(&repo, "source"));
    fs::write(repo.join("d/x"), "later x\n").unwrap();
    fs::write(repo.join("d/y"), "later y\n").unwrap();
    commit_all(&repo, "later");
    fs::write(repo.join("d/x"), "local x\n").unwrap();
    GitVcs::default().write_paths_from(&repo, &source, &["d".into()]).unwrap();
    assert_eq!(fs::read_to_string(repo.join("d/x")).unwrap(), "tree x\n");
    assert_eq!(git_out(&repo, &["show", ":d/x"]), "tree x");
    assert_eq!(fs::read_to_string(repo.join("d/y")).ok().as_deref(), Some("later y\n"));
    assert_eq!(git_out(&repo, &["show", ":d/y"]), "later y");
}

#[test]
fn write_paths_from_subfolder_uses_relative_paths() {
    let tmp = TempDir::new("write-paths-subfolder");
    let repo = init_repo(&tmp.join("repo"));
    fs::create_dir(repo.join("d")).unwrap();
    fs::write(repo.join("d/x"), "tree x\n").unwrap();
    let source = tree(&repo, &commit_all(&repo, "source"));
    fs::write(repo.join("d/x"), "later x\n").unwrap();
    commit_all(&repo, "later");
    fs::write(repo.join("d/x"), "local x\n").unwrap();
    let vcs = GitVcs::default();
    vcs.write_paths_from(&repo.join("d"), &source, &["x".into()]).unwrap();
    assert_eq!(fs::read_to_string(repo.join("d/x")).unwrap(), "tree x\n");
    assert_eq!(git_out(&repo, &["show", ":d/x"]), "tree x");
    assert_message(vcs.write_paths_from(&repo.join("d"), &source, &["missing".into()]), "not in tree: missing");
}

#[test]
fn make_empty_working_copy_creates_branch_or_detached_and_refuses_bad_requests() {
    let tmp = TempDir::new("empty-working-copy");
    let repo = init_repo(&tmp.join("repo"));
    let revision = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let vcs = GitVcs::default();
    for (name, branch) in [("branch-copy", Some("refs/heads/feature")), ("detached-copy", None)] {
        let copy = tmp.join(name);
        vcs.make_empty_working_copy(&repo, &copy, &revision, branch).unwrap();
        let entries: Vec<_> = fs::read_dir(&copy).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(entries, vec![std::ffi::OsString::from(".git")]);
        assert_eq!(git_out(&copy, &["ls-files"]), "");
        assert_eq!(git_out(&copy, &["rev-parse", "HEAD"]), revision.0);
        assert_eq!(git_out(&copy, &["branch", "--show-current"]), if branch.is_some() { "feature" } else { "" });
    }
    assert_eq!(git_out(&repo, &["rev-parse", "refs/heads/feature"]), revision.0);
    assert_eq!(git_out(&repo, &["for-each-ref", "--format=%(refname)", "refs/heads/detached-copy"]), "");
    let existing = tmp.join("exists");
    fs::create_dir(&existing).unwrap();
    for (into, branch, message) in [
        (existing.clone(), None, "into already exists"),
        (tmp.join("missing/copy"), None, "into's parent does not exist"),
        (tmp.join("short"), Some("feature"), "not a full ref name"),
        (tmp.join("tag"), Some("refs/tags/x"), "not a branch ref"),
    ] {
        assert_message(vcs.make_empty_working_copy(&repo, &into, &revision, branch), message);
        if into != existing { assert!(!into.exists()); }
    }
    let taken = tmp.join("taken");
    // `worktree add` refuses an existing branch with exit 255 (measured on git 2.54 and 2.56), passed through as is.
    assert_exit(vcs.make_empty_working_copy(&repo, &taken, &revision, Some("refs/heads/feature")), 255);
    assert!(!taken.exists());
}

#[test]
fn fill_working_copy_writes_every_file_even_after_choosing_paths() {
    let tmp = TempDir::new("fill-working-copy");
    let repo = init_repo(&tmp.join("repo"));
    let revision = add_cone_files(&repo);
    let vcs = GitVcs::default();
    for sparse in [false, true] {
        let copy = tmp.join(if sparse { "sparse" } else { "full" });
        vcs.make_empty_working_copy(&repo, &copy, &revision, None).unwrap();
        if sparse { vcs.choose_paths(&copy, &["d".into()]).unwrap(); }
        vcs.fill_working_copy(&copy).unwrap();
        for (path, contents) in [("README.md", "# fixture\n"), ("src/deep/sub/leaf.ts", "export const leaf = 1;\n"), ("d/file", "d contents\n"), ("e/file", "e contents\n")] {
            assert_eq!(fs::read_to_string(copy.join(path)).unwrap(), contents, "sparse={sparse}, {path}");
        }
        assert!(std::process::Command::new("git").args(["diff-files", "--quiet"])
            .current_dir(&copy).status().expect("git runs").success(), "diff-files failed, sparse={sparse}");
        assert_eq!(git_out(&copy, &["ls-files", "-t"]), "H README.md\nH d/file\nH e/file\nH src/deep/sub/leaf.ts");
        assert_eq!(git_out(&copy, &["status", "--porcelain"]), "");
    }
}

#[test]
fn choose_paths_sets_cones_from_empty_and_populated_indexes() {
    let tmp = TempDir::new("choose-paths");
    let repo = init_repo(&tmp.join("repo"));
    let revision = add_cone_files(&repo);
    let copy = tmp.join("copy");
    let vcs = GitVcs::default();
    vcs.make_empty_working_copy(&repo, &copy, &revision, None).unwrap();
    vcs.choose_paths(&copy, &["d".into()]).unwrap();
    assert_eq!(fs::read_to_string(copy.join("README.md")).unwrap(), "# fixture\n");
    assert_eq!(fs::read_to_string(copy.join("d/file")).unwrap(), "d contents\n");
    assert!(!copy.join("e/file").exists());
    assert_eq!(git_out(&copy, &["ls-files", "-t", "e/file"]), "S e/file");
    assert_eq!(vcs.partial_paths(&copy).unwrap(), vec![PathBuf::from("d")]);
    vcs.choose_paths(&copy, &[]).unwrap();
    assert!(copy.join("README.md").exists());
    assert!(!copy.join("d/file").exists());
    assert!(!copy.join("e/file").exists());
    assert!(!copy.join("src/deep/sub/leaf.ts").exists());
    assert_eq!(vcs.partial_paths(&copy).unwrap(), Vec::<PathBuf>::new());
    vcs.choose_paths(&copy, &["d".into()]).unwrap();
    fs::write(copy.join("d/file"), "staged\n").unwrap();
    git(&copy, &["add", "d/file"]);
    vcs.choose_paths(&copy, &[]).unwrap();
    assert!(copy.join("README.md").exists());
    assert!(!copy.join("e/file").exists());
    assert_eq!(git_out(&copy, &["show", ":d/file"]), "staged");
    assert_eq!(vcs.partial_paths(&copy).unwrap(), Vec::<PathBuf>::new());
    for path in ["", "bad\npath"] {
        assert_message(vcs.choose_paths(&copy, &[path.into()]), &format!("not a usable path: {path:?}"));
    }
}

#[test]
fn add_paths_extends_a_cone_and_refuses_invalid_or_full_copy() {
    let tmp = TempDir::new("add-paths");
    let repo = init_repo(&tmp.join("repo"));
    let revision = add_cone_files(&repo);
    let copy = tmp.join("copy");
    let vcs = GitVcs::default();
    assert_exit(vcs.add_paths(&repo, &["e".into()]), 128);
    vcs.make_empty_working_copy(&repo, &copy, &revision, None).unwrap();
    vcs.choose_paths(&copy, &["d".into()]).unwrap();
    vcs.add_paths(&copy, &["e".into()]).unwrap();
    assert_eq!(fs::read_to_string(copy.join("e/file")).unwrap(), "e contents\n");
    assert_eq!(vcs.partial_paths(&copy).unwrap(), vec![PathBuf::from("d"), PathBuf::from("e")]);
    for path in ["", "bad\npath"] {
        assert_message(vcs.add_paths(&copy, &[path.into()]), &format!("not a usable path: {path:?}"));
    }
}

#[test]
fn remove_working_copy_requires_force_for_untracked_files() {
    let tmp = TempDir::new("remove-working-copy");
    let repo = init_repo(&tmp.join("repo"));
    let vcs = GitVcs::default();
    for dirty in [false, true] {
        let copy = tmp.join(if dirty { "dirty" } else { "clean" });
        add_worktree(&repo, &copy);
        if dirty {
            fs::write(copy.join("untracked"), "untracked\n").unwrap();
            assert_exit(vcs.remove_working_copy(&repo, &copy, false), 128);
            assert_eq!(fs::read_to_string(copy.join("untracked")).unwrap(), "untracked\n");
        }
        vcs.remove_working_copy(&repo, &copy, dirty).unwrap();
        assert!(!copy.exists());
        assert!(!git_out(&repo, &["worktree", "list", "--porcelain"]).contains(copy.to_str().unwrap()));
    }
}
