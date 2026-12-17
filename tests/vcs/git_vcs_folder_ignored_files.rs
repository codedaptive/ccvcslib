// codechi:test zut
//! Ignored files in an arbitrary folder compared with git's per-directory rules.

use crate::test_repo::{git, TempDir};
use ccvcslib::{GitVcs, Vcs, VcsError};
use std::path::{Path, PathBuf};
use std::process::Command;

fn oracle(git_dir: &Path, dir: &Path) -> Vec<PathBuf> {
    let out = Command::new("git")
        .arg(format!("--git-dir={}", git_dir.display()))
        .arg(format!("--work-tree={}", dir.display()))
        .args(["ls-files", "-o", "-i", "-z", "--exclude-per-directory=.gitignore"])
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .output().unwrap();
    assert!(out.status.success(), "git oracle: {}", String::from_utf8_lossy(&out.stderr));
    // The spec differs from git's listing by excluding .jj entries, and a nested repository's folder entry (the caller
    // takes it out).
    out.stdout.split(|b| *b == 0).filter(|s| !s.is_empty())
        .map(|s| std::str::from_utf8(s).unwrap())
        .filter(|s| !s.split('/').any(|component| component == ".jj"))
        .map(PathBuf::from).collect()
}

/// A row: its label, the files written (name, content), and the ignored paths expected.
type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a [&'a str]);

#[test]
fn folder_ignored_files_matches_git() {
    let tmp = TempDir::new("folder-ignored-files");
    let empty = tmp.join("empty-repo");
    std::fs::create_dir(&empty).unwrap();
    git(&empty, &["init", "-q"]);
    let cases: &[Case] = &[
        ("plain", &[(".gitignore", "*.tmp\n"), ("x.tmp", ""), ("sub/y.tmp", ""), ("keep", "")], &["sub/y.tmp", "x.tmp"]),
        ("anchored", &[(".gitignore", "/root.txt\n"), ("root.txt", ""), ("sub/root.txt", "")], &["root.txt"]),
        ("directory", &[(".gitignore", "build/\n"), ("build/a", ""), ("build/deep/b", ""), ("else/build", "")], &["build/a", "build/deep/b"]),
        ("leading-starstar", &[(".gitignore", "**/x.log\n"), ("x.log", ""), ("a/b/x.log", "")], &["a/b/x.log", "x.log"]),
        ("trailing-starstar", &[(".gitignore", "a/**\n"), ("a/x", ""), ("a/b/y", ""), ("other/x", "")], &["a/b/y", "a/x"]),
        ("inside-starstar", &[(".gitignore", "a/**/x\n"), ("a/x", ""), ("a/b/c/x", "")], &["a/b/c/x", "a/x"]),
        ("reinclude", &[(".gitignore", "*.log\n!keep.log\n"), ("drop.log", ""), ("keep.log", "")], &["drop.log"]),
        ("excluded-parent", &[(".gitignore", "out/\n!out/keep\n"), ("out/keep", ""), ("out/drop", "")], &["out/drop", "out/keep"]),
        ("escaped", &[(".gitignore", "\\#name\n"), ("#name", ""), ("name", "")], &["#name"]),
        ("trailing-space", &[(".gitignore", "space \n"), ("space", ""), ("spaces", "")], &["space"]),
        ("nested-rules", &[(".gitignore", "*.log\n"), ("sub/.gitignore", "!keep.log\n"), ("sub/keep.log", ""), ("sub/drop.log", "")], &["sub/drop.log"]),
        ("jj", &[(".gitignore", "*.tmp\n"), ("x.tmp", ""), (".jj/.gitignore", "/*.tmp\n"), (".jj/state", ""), (".jj/deep/file", ""), (".jj/y.tmp", "")], &["x.tmp"]),
        ("jj-file", &[(".gitignore", "*\n"), (".jj", ""), ("a", "")], &[".gitignore", "a"]),
        ("jj-file-excluded", &[(".gitignore", "out/\n"), ("out/.jj", ""), ("out/keep", "")], &["out/keep"]),
        ("jj-nested", &[(".gitignore", "*.tmp\n"), ("sub/.jj/.gitignore", "/*.tmp\n"), ("sub/.jj/state", ""), ("sub/.jj/a.tmp", ""), ("sub/b.tmp", "")], &["sub/b.tmp"]),
        ("nested-repo", &[(".gitignore", "*.tmp\n"), ("outside.tmp", ""), ("child/.git/config", ""), ("child/inside.tmp", "")], &["outside.tmp"]),
        ("nested-repo-ignored", &[(".gitignore", "build/\n"), ("build/a", ""), ("build/sub/inside", "")], &["build/a"]),
        ("outer-rules", &[(".gitignore", "*.tmp\n"), ("inside.tmp", ""), ("outer-only.log", "")], &["inside.tmp"]),
        ("tracked", &[(".gitignore", "*.tmp\n"), ("tracked.tmp", "")], &["tracked.tmp"]),
    ];
    // Unix only: an escaped space differs from a plain one only at a line's end, where it is kept, so such a pattern
    // matches only names ending in a space, and Windows drops a file name's trailing space.
    #[cfg(unix)]
    let unix_only: &[Case] = &[("escaped-space", &[(".gitignore", "space\\ \n"), ("space ", ""), ("space", "")], &["space "])];
    #[cfg(not(unix))]
    let unix_only: &[Case] = &[];
    for (label, files, expected) in cases.iter().chain(unix_only) {
        let parent = tmp.join(label);
        std::fs::create_dir(&parent).unwrap();
        let dir = if *label == "outer-rules" {
            git(&parent, &["init", "-q"]);
            std::fs::write(parent.join(".gitignore"), "*.log\n").unwrap();
            let child = parent.join("child");
            std::fs::create_dir(&child).unwrap();
            child
        } else { parent };
        for (name, content) in *files {
            let path = dir.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
        if *label == "nested-repo" {
            git(&dir.join("child"), &["init", "-q"]);
        }
        if *label == "nested-repo-ignored" {
            git(&dir.join("build/sub"), &["init", "-q"]);
        }
        if *label == "tracked" {
            git(&dir, &["init", "-q"]);
            git(&dir, &["add", "-f", "tracked.tmp"]);
        }
        let mut from_git = oracle(&empty.join(".git"), &dir);
        if *label == "nested-repo-ignored" {
            // Git names the nested repository only as a folder entry; an answer of files leaves it out.
            let folder_entry = PathBuf::from("build/sub/");
            assert!(from_git.contains(&folder_entry), "git fixture: {label} lists {}", folder_entry.display());
            from_git.retain(|path| path != &folder_entry);
        }
        assert_eq!(from_git, expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "git fixture: {label}");
        assert_eq!(GitVcs::default().folder_ignored_files(&dir), Ok(from_git), "{label}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let dir = tmp.join("links");
        let target = tmp.join("link-target");
        std::fs::create_dir(&dir).unwrap();
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("hidden"), "data").unwrap();
        std::fs::write(dir.join(".gitignore"), "link\n").unwrap();
        symlink(&target, dir.join("link")).unwrap();
        let from_git = oracle(&empty.join(".git"), &dir);
        assert_eq!(from_git, vec![PathBuf::from("link")], "git fixture: ignored symlink");
        assert_eq!(GitVcs::default().folder_ignored_files(&dir), Ok(from_git), "ignored symlink is not followed");
    }
    let file = tmp.join("not-a-directory");
    std::fs::write(&file, "x").unwrap();
    for (label, dir) in [("missing", tmp.join("missing")), ("file", file)] {
        assert!(
            matches!(
                GitVcs::default().folder_ignored_files(&dir),
                Err(VcsError::Failed(failure)) if failure.message.contains(&dir.display().to_string())
            ),
            "{label}"
        );
    }
}
