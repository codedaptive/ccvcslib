// codechi:test zit
//! Sparse checkout removal through `Vcs` against real git.

use std::fs;
use std::path::{Path, PathBuf};

use ccvcslib::{GitVcs, Revision, Vcs};
use crate::git_fixture::{commit_all, git_out};
use crate::test_repo::{add_worktree, git, init_repo, TempDir};

fn fixture(tmp: &TempDir) -> PathBuf {
    let repo = init_repo(&tmp.join("repo"));
    for (path, bytes) in [("d/file", "d contents\n"), ("d/deleted", "delete me\n"), ("e/file", "e contents\n")] {
        fs::create_dir_all(repo.join(path).parent().unwrap()).unwrap();
        fs::write(repo.join(path), bytes).unwrap();
    }
    commit_all(&repo, "sparse files");
    repo
}

fn assert_off(dir: &Path) {
    assert_eq!(GitVcs::default().is_sparse(dir), Ok(false));
    assert_eq!(git_out(dir, &["config", "--bool", "--default", "false", "--get", "core.sparseCheckout"]), "false");
    let tags = git_out(dir, &["ls-files", "-t"]);
    assert!(!tags.lines().any(|line| line.starts_with("S ")), "{tags}");
}

fn assert_files(dir: &Path) {
    for (path, bytes) in [
        ("README.md", "# fixture\n"), ("src/deep/sub/leaf.ts", "export const leaf = 1;\n"),
        ("d/file", "d contents\n"), ("d/deleted", "delete me\n"), ("e/file", "e contents\n"),
    ] {
        assert_eq!(fs::read_to_string(dir.join(path)).unwrap(), bytes, "{path}");
    }
}

macro_rules! sparse_rows {
    ($( $name:ident => ($args:expr, $folder:literal) ),* $(,)?) => { $(
        #[test]
        fn $name() {
            let tmp = TempDir::new(stringify!($name));
            let repo = fixture(&tmp);
            git(&repo, $args);
            assert!(!repo.join("e/file").exists());
            assert_eq!(git_out(&repo, &["ls-files", "-t", "e/file"]), "S e/file");
            assert_eq!(GitVcs::default().sparse_off(&repo.join($folder)), Ok(()));
            assert_files(&repo);
            assert_off(&repo);
        }
    )* };
}

sparse_rows! {
    sparse_off_cone => (&["sparse-checkout", "set", "--cone", "d"], ""),
    sparse_off_cone_from_subfolder => (&["sparse-checkout", "set", "--cone", "d"], "d"),
    sparse_off_no_cone => (&["sparse-checkout", "set", "--no-cone", "/d/*"], ""),
}

#[test]
fn sparse_off_keeps_local_changes() {
    let tmp = TempDir::new("sparse-off-changes");
    let repo = fixture(&tmp);
    git(&repo, &["sparse-checkout", "set", "--cone", "d"]);
    fs::write(repo.join("d/file"), "local edit\n").unwrap();
    fs::remove_file(repo.join("d/deleted")).unwrap();
    fs::write(repo.join("untracked"), "untracked bytes\n").unwrap();
    assert_eq!(GitVcs::default().sparse_off(&repo), Ok(()));
    assert_eq!(fs::read(repo.join("d/file")).unwrap(), b"local edit\n");
    assert!(!repo.join("d/deleted").exists());
    assert_eq!(fs::read(repo.join("untracked")).unwrap(), b"untracked bytes\n");
    assert_eq!(git_out(&repo, &["ls-files", "--others", "--exclude-standard"]), "untracked");
    assert_eq!(fs::read(repo.join("e/file")).unwrap(), b"e contents\n");
    assert_off(&repo);
}

#[test]
fn sparse_off_keeps_untracked_file_at_left_out_path() {
    let tmp = TempDir::new("sparse-off-obstruction");
    let repo = fixture(&tmp);
    git(&repo, &["sparse-checkout", "set", "--cone", "d"]);
    assert!(!repo.join("e/file").exists());
    fs::create_dir_all(repo.join("e")).unwrap();
    fs::write(repo.join("e/file"), "untracked bytes\n").unwrap();
    assert_eq!(GitVcs::default().sparse_off(&repo), Ok(()));
    assert_eq!(fs::read(repo.join("e/file")).unwrap(), b"untracked bytes\n");
    assert_eq!(git_out(&repo, &["status", "--porcelain", "--", "e/file"]), "M e/file");
    assert_off(&repo);
}

#[test]
fn sparse_off_leaves_a_whole_copy_unchanged() {
    let tmp = TempDir::new("sparse-off-whole");
    let repo = fixture(&tmp);
    let index = git_out(&repo, &["ls-files", "-s", "-t"]);
    let config = fs::read(repo.join(".git/config")).unwrap();
    assert_eq!(GitVcs::default().sparse_off(&repo), Ok(()));
    assert_files(&repo);
    assert_eq!(git_out(&repo, &["ls-files", "-s", "-t"]), index);
    assert_eq!(fs::read(repo.join(".git/config")).unwrap(), config);
    assert_off(&repo);
}

#[test]
fn sparse_off_fills_a_copy_without_an_index() {
    let tmp = TempDir::new("sparse-off-no-index");
    let repo = fixture(&tmp);
    let revision = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let copy = tmp.join("empty");
    let vcs = GitVcs::default();
    vcs.make_empty_working_copy(&repo, &copy, &revision, None).unwrap();
    let admin = git_out(&copy, &["rev-parse", "--absolute-git-dir"]);
    assert!(!Path::new(&admin).join("index").exists());
    assert_eq!(vcs.sparse_off(&copy), Ok(()));
    assert_files(&copy);
    git(&copy, &["diff-index", "--cached", "--quiet", "HEAD"]);
    assert_off(&copy);
}

#[test]
fn sparse_off_fills_a_copy_without_an_index_from_a_relative_dir() {
    let tmp = TempDir::new("sparse-off-relative-no-index");
    let repo = fixture(&tmp).canonicalize().unwrap();
    for path in ["README.md", "src/deep/sub/leaf.ts", "d/file", "d/deleted", "e/file"] {
        fs::remove_file(repo.join(path)).unwrap();
    }
    fs::remove_file(repo.join(".git/index")).unwrap();

    let cwd = std::env::current_dir().unwrap().canonicalize().unwrap();
    let common = cwd.components().zip(repo.components()).take_while(|(a, b)| a == b).count();
    let mut relative = PathBuf::new();
    for _ in common..cwd.components().count() {
        relative.push("..");
    }
    for component in repo.components().skip(common) {
        relative.push(component.as_os_str());
    }
    assert!(relative.is_relative());
    assert_eq!(GitVcs::default().sparse_off(&relative), Ok(()));
    assert_files(&repo);
    git(&repo, &["diff-index", "--cached", "--quiet", "HEAD"]);
    assert_off(&repo);
}

#[test]
fn sparse_off_changes_only_the_linked_copy() {
    let tmp = TempDir::new("sparse-off-linked");
    let repo = fixture(&tmp);
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    git(&repo, &["sparse-checkout", "set", "--cone", "d"]);
    git(&linked, &["sparse-checkout", "set", "--cone", "e"]);
    let main_index = git_out(&repo, &["ls-files", "-s", "-t"]);
    assert!(!repo.join("e/file").exists());
    assert!(!linked.join("d/file").exists());
    assert_eq!(GitVcs::default().sparse_off(&linked), Ok(()));
    assert_files(&linked);
    assert_off(&linked);
    assert_eq!(git_out(&repo, &["ls-files", "-s", "-t"]), main_index);
    assert_eq!(git_out(&repo, &["ls-files", "-t", "e/file"]), "S e/file");
    assert!(!repo.join("e/file").exists());
    assert_eq!(fs::read(repo.join("d/file")).unwrap(), b"d contents\n");
    assert_eq!(GitVcs::default().is_sparse(&repo), Ok(true));
}

#[test]
fn sparse_off_second_call_leaves_the_result_unchanged() {
    let tmp = TempDir::new("sparse-off-twice");
    let repo = fixture(&tmp);
    git(&repo, &["sparse-checkout", "set", "--cone", "d"]);
    let vcs = GitVcs::default();
    assert_eq!(vcs.sparse_off(&repo), Ok(()));
    assert_files(&repo);
    assert_off(&repo);
    let index = git_out(&repo, &["ls-files", "-s", "-t"]);
    let config = fs::read(repo.join(".git/config")).unwrap();
    assert_eq!(vcs.sparse_off(&repo), Ok(()));
    assert_files(&repo);
    assert_off(&repo);
    assert_eq!(git_out(&repo, &["ls-files", "-s", "-t"]), index);
    assert_eq!(fs::read(repo.join(".git/config")).unwrap(), config);
}

#[test]
fn sparse_off_finishes_a_stopped_run() {
    let tmp = TempDir::new("sparse-off-stopped");
    let repo = fixture(&tmp);
    git(&repo, &["sparse-checkout", "set", "--cone", "d"]);
    // The full pattern was written, but the index and working copy still have sparse entries.
    fs::write(repo.join(".git/info/sparse-checkout"), "/*\n").unwrap();
    assert_eq!(git_out(&repo, &["ls-files", "-t", "e/file"]), "S e/file");
    assert!(!repo.join("e/file").exists());
    assert!(!repo.join(".git/index.lock").exists());
    assert_eq!(GitVcs::default().sparse_off(&repo), Ok(()));
    assert_files(&repo);
    assert_off(&repo);
}
