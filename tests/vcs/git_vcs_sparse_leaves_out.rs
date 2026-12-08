//! Sparse-pattern answers compared with git's check-rules command.

use crate::test_repo::{add_worktree, git, init_repo, TempDir};
use ccvcslib::{GitVcs, Vcs, VcsError};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn git_leaves_out(dir: &Path, path: &str, no_cone: bool) -> bool {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir).args(["sparse-checkout", "check-rules", "-z"]);
    if no_cone { cmd.arg("--no-cone"); }
    let mut child = cmd.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE").env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(path.as_bytes()).unwrap();
    input.write_all(&[0]).unwrap();
    drop(input);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "git check-rules {path:?}: {}", String::from_utf8_lossy(&out.stderr));
    assert!(out.stdout.is_empty() || out.stdout == [path.as_bytes(), &[0]].concat(), "unexpected git output for {path:?}");
    out.stdout.is_empty()
}

#[test]
fn sparse_leaves_out_matches_git() {
    let tmp = TempDir::new("sparse-leaves-out");
    let repo = init_repo(&tmp.join("repo"));
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    for path in ["README.md", "src/deep/sub/leaf.ts", "other/file"] {
        assert_eq!(GitVcs::default().sparse_leaves_out(&repo, path), Ok(false), "no patterns: {path}");
    }
    git(&repo, &["sparse-checkout", "set", "a/b"]);
    git(&linked, &["sparse-checkout", "set", "other"]);
    let no_cone = init_repo(&tmp.join("no-cone"));
    git(&no_cone, &["sparse-checkout", "set", "--no-cone", "/*", "!/secret/", "/a/**/keep.txt", "!/a/**/drop.txt"]);
    // A file's own pattern decides before a later `!` of a folder above it: git asks the path, then each folder up.
    let order = init_repo(&tmp.join("order"));
    git(&order, &["sparse-checkout", "set", "--no-cone", "/a/b/f", "!/a/"]);
    let noslash = init_repo(&tmp.join("noslash"));
    git(&noslash, &["sparse-checkout", "set", "--no-cone", "*.txt"]);
    let slash = init_repo(&tmp.join("slash"));
    git(&slash, &["sparse-checkout", "set", "--no-cone", "a/*.txt"]);
    let mut failures = Vec::new();
    for (label, dir, path, no_cone_mode, expected) in [
        ("cone top", &repo, "top.txt", false, false),
        ("cone parent file", &repo, "a/parent.txt", false, false),
        ("cone in", &repo, "a/b/file.txt", false, false),
        ("cone outside", &repo, "elsewhere/file.txt", false, true),
        ("cone folder", &repo, "a/b/", false, false),
        ("no-cone top", &no_cone, "top.txt", true, false),
        ("no-cone exclusion", &no_cone, "secret/file", true, true),
        ("no-cone starstar include", &no_cone, "a/x/keep.txt", true, false),
        ("no-cone starstar exclude", &no_cone, "a/x/drop.txt", true, true),
        ("no-cone folder", &no_cone, "secret/", true, true),
        ("no-cone own pattern first", &order, "a/b/f", true, false),
        ("no-cone folder above decides", &order, "a/b/g", true, true),
        ("no slash top", &noslash, "x.txt", true, false),
        ("no slash deep", &noslash, "a/b/x.txt", true, false),
        ("no slash nested", &noslash, "c/x.txt", true, false),
        ("slash top", &slash, "a/x.txt", true, false),
        ("slash anchored", &slash, "b/a/x.txt", true, true),
        ("slash star does not cross folders", &slash, "a/b/x.txt", true, true),
        ("linked own inclusion", &linked, "other/file", false, false),
        ("linked own exclusion", &linked, "a/b/file.txt", false, true),
    ] {
        if std::panic::catch_unwind(|| {
            let from_git = git_leaves_out(dir, path, no_cone_mode);
            assert_eq!(from_git, expected, "git fixture: {label}");
            assert_eq!(GitVcs::default().sparse_leaves_out(dir, path), Ok(from_git), "{label}");
        }).is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
    git(&repo, &["sparse-checkout", "disable"]);
    assert!(repo.join(".git/info/sparse-checkout").exists(), "disabled retains patterns");
    for (path, expected) in [("a/b/file.txt", false), ("outside/file.txt", true)] {
        assert_eq!(git_leaves_out(&repo, path, false), expected, "git disabled: {path}");
        assert_eq!(GitVcs::default().sparse_leaves_out(&repo, path), Ok(expected), "disabled: {path}");
    }
    let no_git = tmp.join("plain");
    std::fs::create_dir(&no_git).unwrap();
    assert_eq!(GitVcs::default().sparse_leaves_out(&no_git, "f"), Err(VcsError::Failed("no .git of its own".into())), "no own .git");
    for path in ["", "a//", "../x"] {
        assert_eq!(GitVcs::default().sparse_leaves_out(&repo, path),
            Err(VcsError::Failed(format!("not a usable path: {path:?}").into())), "invalid {path:?}");
    }
}
