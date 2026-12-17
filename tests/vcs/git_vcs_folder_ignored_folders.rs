// codechi:test zut
//! Folders ignored by their own rules, compared with git's per-directory matching.

use crate::test_repo::{add_worktree, git, init_repo, TempDir};
use ccvcslib::{GitVcs, VcsError};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn oracle(git_dir: &Path, dir: &Path, folder: &Path) -> bool {
    let mut child = Command::new("git")
        .arg(format!("--git-dir={}", git_dir.display()))
        .arg(format!("--work-tree={}", dir.display()))
        .args(["check-ignore", "--no-index", "-z", "--stdin"])
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    // Git inspects a real folder without a trailing slash, including for folder-only patterns.
    let mut input = folder.to_str().unwrap().as_bytes().to_vec();
    input.push(0);
    child.stdin.take().unwrap().write_all(&input).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(matches!(out.status.code(), Some(0 | 1)), "git oracle: {}", String::from_utf8_lossy(&out.stderr));
    if out.status.success() {
        assert_eq!(out.stdout, input);
        true
    } else {
        assert!(out.stdout.is_empty());
        false
    }
}

fn reached(dir: &Path, at: &Path, listed: &[PathBuf], folders: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir.join(at)).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() == ".git" || entry.file_name() == ".jj" || !entry.file_type().unwrap().is_dir() {
            continue;
        }
        let rel = at.join(entry.file_name());
        folders.push(rel.clone());
        if !listed.contains(&rel) && std::fs::symlink_metadata(dir.join(&rel).join(".git")).is_err() {
            reached(dir, &rel, listed, folders);
        }
    }
}

type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a [&'a str]);

#[test]
fn folder_ignored_folders_matches_git() {
    let tmp = TempDir::new("folder-ignored-folders");
    let empty = tmp.join("empty-repo");
    std::fs::create_dir(&empty).unwrap();
    git(&empty, &["init", "-q"]);
    let repo = init_repo(&tmp.join("worktree-source"));
    let cases: &[Case] = &[
        ("folder-only", &[(".gitignore", "build/\n"), ("build/file", ""), ("a/build/file", ""), ("else/build", "")], &["a/build", "build"]),
        ("plain", &[(".gitignore", "cache\n"), ("cache/file", ""), ("sub/cache/file", "")], &["cache", "sub/cache"]),
        ("anchored", &[(".gitignore", "/out/\n"), ("out/file", ""), ("sub/out/file", "")], &["out"]),
        ("excluded-parent", &[(".gitignore", "out/\n!out/keep/\n"), ("out/keep/file", "")], &["out"]),
        ("ignored-repo", &[(".gitignore", "child/\ninside/\n"), ("child/inside/file", "")], &["child"]),
        ("nested-repo", &[(".gitignore", "inside/\n"), ("child/inside/file", "")], &[]),
        ("linked-worktree", &[(".gitignore", "inside/\n")], &[]),
        ("linked-worktree-kept-out", &[(".gitignore", "wt/\nsub/\n")], &["wt"]),
        ("jj", &[(".gitignore", ".jj/\ninside/\n"), (".jj/inside/file", ""), ("sub/.jj/inside/file", "")], &[]),
        #[cfg(unix)]
        ("link", &[(".gitignore", "build/\n")], &[]),
        ("files-only", &[(".gitignore", "*.o\n"), ("objects/a.o", ""), ("objects/sub/b.o", "")], &[]),
    ];
    for (label, files, expected) in cases {
        let dir = tmp.join(label);
        std::fs::create_dir(&dir).unwrap();
        for (name, content) in *files {
            let path = dir.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
        if *label == "ignored-repo" || *label == "nested-repo" {
            git(&dir.join("child"), &["init", "-q"]);
        }
        if *label == "linked-worktree" {
            add_worktree(&repo, &dir.join("child"));
            std::fs::create_dir(dir.join("child/inside")).unwrap();
            std::fs::write(dir.join("child/inside/file"), "").unwrap();
        }
        if *label == "linked-worktree-kept-out" {
            add_worktree(&repo, &dir.join("wt"));
        }
        #[cfg(unix)]
        if *label == "link" {
            let target = tmp.join("link-target");
            std::fs::create_dir(&target).unwrap();
            std::fs::write(target.join("file"), "").unwrap();
            std::os::unix::fs::symlink(&target, dir.join("build")).unwrap();
        }
        let expected: Vec<PathBuf> = expected.iter().map(PathBuf::from).collect();
        assert_eq!(<GitVcs as ccvcslib::Vcs>::folder_ignored_folders(&GitVcs::default(), &dir), Ok(expected.clone()), "{label}");
        let mut folders = Vec::new();
        reached(&dir, Path::new(""), &expected, &mut folders);
        for folder in &folders {
            assert_eq!(oracle(&empty.join(".git"), &dir, folder), expected.contains(folder), "{label}: {}", folder.display());
        }
        for folder in &expected {
            for parent in folder.ancestors().skip(1).take_while(|p| !p.as_os_str().is_empty()) {
                assert!(!oracle(&empty.join(".git"), &dir, parent), "{label}: parent {}", parent.display());
            }
        }
    }
    let file = tmp.join("not-a-directory");
    std::fs::write(&file, "x").unwrap();
    for (label, dir) in [("missing", tmp.join("missing")), ("file", file)] {
        assert!(
            matches!(
                <GitVcs as ccvcslib::Vcs>::folder_ignored_folders(&GitVcs::default(), &dir),
                Err(VcsError::Failed(failure)) if failure.message.contains(&dir.display().to_string())
            ),
            "{label}"
        );
    }
}
