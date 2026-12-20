// codechi:test zit
use crate::{git_on_path, git_program};
use crate::TempDir;
use std::ffi::OsString;

fn exe(dir: &std::path::Path) -> std::path::PathBuf {
    let name = if cfg!(windows) { "git.exe" } else { "git" };
    std::fs::create_dir_all(dir).unwrap();
    let file = dir.join(name);
    std::fs::write(&file, b"").unwrap();
    file
}

#[test]
fn skips_empty_and_relative_entries_and_takes_the_first_absolute_one() {
    let tmp = TempDir::new("git-on-path");
    let first = exe(&tmp.join("first"));
    exe(&tmp.join("second"));
    let sep = if cfg!(windows) { ";" } else { ":" };
    let path = OsString::from(format!(
        "{sep}relative{sep}.{sep}{}{sep}{}",
        tmp.join("first").display(),
        tmp.join("second").display()
    ));
    assert_eq!(git_on_path(&path, None), Some(first));
}

#[test]
fn a_git_only_in_a_relative_entry_is_not_found() {
    let tmp = TempDir::new("git-relative-only");
    exe(&tmp.join("rel"));
    let here = std::env::current_dir().unwrap();
    std::env::set_current_dir(&tmp.path).unwrap();
    let found = git_on_path(&OsString::from("rel"), None);
    std::env::set_current_dir(here).unwrap();
    assert_eq!(found, None);
}

#[test]
fn git_program_searches_path_again_when_the_kept_file_is_gone() {
    let tmp = TempDir::new("git-cache");
    exe(&tmp.join("first"));
    exe(&tmp.join("second"));
    let path = std::env::join_paths([tmp.join("first"), tmp.join("second")]).unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "commands::git_program_tests::child_git_program_searches_path_again", "--test-threads=1"])
        .env("CCVCSLIB_GIT_PROGRAM_CACHE_CHILD", &tmp.path)
        .env("PATH", path)
        .env("PATHEXT", ".EXE")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{stdout}");
}

#[test]
fn child_git_program_searches_path_again() {
    let Some(root) = std::env::var_os("CCVCSLIB_GIT_PROGRAM_CACHE_CHILD") else {
        return;
    };
    let root = std::path::PathBuf::from(root);
    let name = if cfg!(windows) { "git.exe" } else { "git" };
    let first = root.join("first").join(name);
    assert_eq!(git_program(), Some(first.clone()));
    std::fs::remove_file(first).unwrap();
    assert_eq!(git_program(), Some(root.join("second").join(name)));
}
