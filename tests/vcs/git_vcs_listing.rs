// codechi:test zit

use std::path::{Path, PathBuf};

use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{GitVcs, Vcs, VcsError, WorkingCopyFiles};

use crate::git_fixture::commit_all;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn dirty_paths_from_a_subfolder_name_both_ends_of_a_rename_and_an_untracked_file() {
    let tmp = TempDir::new("vcs-dirty");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["mv", "src/deep/sub/leaf.ts", "src/deep/sub/moved.ts"]);
    std::fs::write(repo.join("src/untracked.ts"), "u\n").unwrap();
    std::fs::write(repo.join("outside.ts"), "o\n").unwrap();
    assert_eq!(
        GitVcs::default().dirty_paths(&repo.join("src")),
        Ok(strings(&["deep/sub/leaf.ts", "deep/sub/moved.ts", "untracked.ts"])),
        "relative to src/, outside.ts left out"
    );
}

#[test]
fn files_lists_tracked_nested_and_untracked_but_not_ignored() {
    let tmp = TempDir::new("vcs-files");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join(".gitignore"), "*.log\n").unwrap();
    commit_all(&repo, "ignore logs");
    init_repo(&repo.join("vendor/nested"));
    git(&repo, &["add", "vendor/nested"]);
    std::fs::write(repo.join("debug.log"), "ignored\n").unwrap();
    std::fs::create_dir_all(repo.join("newdir")).unwrap();
    std::fs::write(repo.join("newdir/f.txt"), "f\n").unwrap();
    let expected = WorkingCopyFiles {
        tracked: [".gitignore", "README.md", "src/deep/sub/leaf.ts"].into_iter().map(PathBuf::from).collect(),
        nested: vec![PathBuf::from("vendor/nested")],
        untracked: vec![PathBuf::from("newdir/f.txt")],
    };
    assert_eq!(GitVcs::default().files(&repo), Ok(expected));
}

#[test]
fn is_ignored_reads_the_working_copys_rules() {
    let tmp = TempDir::new("vcs-is-ignored");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join(".gitignore"), "*.log\n").unwrap();
    std::fs::write(repo.join("debug.log"), "x\n").unwrap();
    let vcs = GitVcs::default();
    assert_eq!(vcs.is_ignored(&repo, Path::new("debug.log")), Ok(true));
    assert_eq!(vcs.is_ignored(&repo, &repo.join("debug.log")), Ok(true), "an absolute path");
    assert_eq!(vcs.is_ignored(&repo, Path::new("README.md")), Ok(false));
    assert_eq!(vcs.is_ignored(&tmp.path, Path::new("debug.log")), Err(VcsError::NotAWorkingCopy));
}

#[test]
fn ignored_folders_collapse_a_wholly_ignored_folder() {
    let tmp = TempDir::new("vcs-ignored-folders");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join(".gitignore"), "*.log\nbuild/\n").unwrap();
    commit_all(&repo, "ignore rules");
    std::fs::create_dir_all(repo.join("build/deep")).unwrap();
    std::fs::write(repo.join("build/deep/out.bin"), "b\n").unwrap();
    std::fs::write(repo.join("build/top.bin"), "b\n").unwrap();
    std::fs::write(repo.join("debug.log"), "l\n").unwrap();
    std::fs::write(repo.join("src/trace.log"), "l\n").unwrap();
    let paths = GitVcs::default().ignored_folders(&repo).unwrap();
    assert_eq!(paths.iter().map(|p| p.as_os_str().as_encoded_bytes()).collect::<Vec<_>>(),
        vec![b"build/".as_slice(), b"debug.log", b"src/trace.log"]);
}

#[test]
fn untracked_folders_collapse_a_wholly_untracked_folder() {
    let tmp = TempDir::new("vcs-untracked-folders");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::create_dir_all(repo.join("newdir/inner")).unwrap();
    std::fs::write(repo.join("newdir/inner/f.txt"), "f\n").unwrap();
    std::fs::write(repo.join("newdir/g.txt"), "g\n").unwrap();
    std::fs::write(repo.join("src/loose.ts"), "l\n").unwrap();
    let paths = GitVcs::default().untracked_folders(&repo).unwrap();
    assert_eq!(paths.iter().map(|p| p.as_os_str().as_encoded_bytes()).collect::<Vec<_>>(),
        vec![b"newdir/".as_slice(), b"src/loose.ts"]);
}

#[test]
fn ignore_rule_files_are_info_exclude_then_core_excludes_file_with_a_tilde_expanded() {
    let tmp = TempDir::new("vcs-rule-files");
    let repo = init_repo(&tmp.join("repo"));
    let exclude = repo.join(".git/info/exclude");
    git(&repo, &["config", "core.excludesFile", "~/tessera-it-ignore"]);
    let home = std::env::var_os("HOME")
        .or_else(|| if cfg!(windows) { std::env::var_os("USERPROFILE") } else { None });
    let configured = home
        .map_or_else(|| PathBuf::from("~/tessera-it-ignore"), |home| PathBuf::from(home).join("tessera-it-ignore"));
    assert_eq!(GitVcs::default().ignore_rule_files(&repo), Ok(vec![exclude.clone(), configured]));
    let absolute = tmp.join("rules/ignore");
    git(&repo, &["config", "core.excludesFile", absolute.to_str().unwrap()]);
    assert_eq!(GitVcs::default().ignore_rule_files(&repo), Ok(vec![exclude, absolute]));
}

#[test]
fn nested_repositories_are_the_gitlinks() {
    let tmp = TempDir::new("vcs-nested");
    let repo = init_repo(&tmp.join("repo"));
    assert_eq!(GitVcs::default().nested_repositories(&repo), Ok(vec![]));
    init_repo(&repo.join("vendor/nested"));
    git(&repo, &["add", "vendor/nested"]);
    assert_eq!(GitVcs::default().nested_repositories(&repo), Ok(vec![PathBuf::from("vendor/nested")]));
}

#[test]
fn untracked_folders_list_an_untracked_clone_as_one_entry() {
    let tmp = TempDir::new("vcs-untracked-clone");
    let repo = init_repo(&tmp.join("repo"));
    init_repo(&repo.join("clone"));
    std::fs::write(repo.join("loose.ts"), "l\n").unwrap();
    let paths = GitVcs::default().untracked_folders(&repo).unwrap();
    assert_eq!(paths.iter().map(|p| p.as_os_str().as_encoded_bytes()).collect::<Vec<_>>(),
        vec![b"clone/".as_slice(), b"loose.ts"]);
}
